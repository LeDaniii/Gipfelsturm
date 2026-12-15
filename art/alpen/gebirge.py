"""Blender 5.3: Gestein, Seilbahnstütze und fahrbare Kabine in Originalgröße."""
from pathlib import Path
from math import cos, sin, tau
from random import Random
import struct
import bpy
import bmesh
from mathutils import Vector, noise, Matrix

base = Path(__file__).resolve().parent
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.unit_settings.system = 'METRIC'
scene.render.engine = 'CYCLES'
scene.cycles.samples = 12
scene.render.resolution_x = 1100
scene.render.resolution_y = 760
scene.render.resolution_percentage = 100
scene.world = bpy.data.worlds.new("Winterhimmel")
scene.world.color = (0.55,0.68,0.87)
scene.view_settings.view_transform = 'AgX'
materials = {}
groups = []
random = Random(260103)
noise.seed_set(913)
def group(name, translation):
    global collection
    collection=bpy.data.collections.new(name)
    scene.collection.children.link(collection)
    groups.append((collection,Vector(translation)))

def mesh(name,verts,faces,col,kind=0,bevel=0,gloss=.1,smooth=False):
    data=bpy.data.meshes.new(name)
    data.from_pydata(verts,[],faces)
    data.update()
    o=bpy.data.objects.new(name,data)
    collection.objects.link(o)
    rgb=tuple(((col >> (16-8*j))&255)/255 for j in range(3))
    if col not in materials:
        mat=bpy.data.materials.new(name+" "+hex(col))
        mat.diffuse_color=tuple(c**2.2 for c in rgb)+(1.,)
        mat.use_nodes=True
        bs=mat.node_tree.nodes.get('Principled BSDF')
        bs.inputs['Base Color'].default_value=mat.diffuse_color
        bs.inputs['Roughness'].default_value=1.-gloss
        if kind==17:bs.inputs['Metallic'].default_value=.65
        materials[col]=mat
    o.data.materials.append(materials[col])
    o['rgb']=rgb
    o['kind']=kind
    o['gloss']=gloss
    if smooth:
        for poly in data.polygons:poly.use_smooth=True
    if bevel:
        b=o.modifiers.new("Kantenradius",'BEVEL')
        b.width=bevel
        b.segments=2
        b.limit_method='ANGLE'
        b.angle_limit=.329
        b.harden_normals=True
    return o

def box(name,p,sz,col,bevel=0,gloss=.1,kind=0):
    x,y,z=[s*.5 for s in sz]
    v=[(a,b,c) for c in [-z,z] for a,b in [(-x,-y),(x,-y),(x,y),(-x,y)]]
    f=[(3,2,1,0),(4,5,6,7)]+[(i,(i+1)%4,(i+1)%4+4,i+4) for i in range(4)]
    o=mesh(name,v,f,col,kind,bevel,gloss)
    o.location=p
    return o

def tube(name,a,b,r,c,segments=8,r2=None):
    v=[];f=[]
    a,b=Vector(a),Vector(b)
    d=(b-a).normalized()
    x=d.orthogonal().normalized()
    y=d.cross(x)
    for p,radius in [(a,r),(b,r2 if r2 is not None else r)]:
        for j in range(segments):
            v.append(p+(x*cos(tau*j/segments)+y*sin(tau*j/segments))*radius)
    for i in range(segments):
        j=(i+1)%segments
        f.append((i,j,j+segments,i+segments))
    f.extend([tuple(reversed(range(segments))),tuple(range(segments,segments*2))])
    return mesh(name,v,f,c,0,0,.33)

def crag(idx,offset,radius,ang,detail):
    bm=bmesh.new()
    bmesh.ops.create_icosphere(bm,subdivisions=detail,radius=1)
    seed=Vector((idx*1.35,idx*2.7,idx*.54))
    for vert in bm.verts:
        d=vert.co.normalized()
        # Abgewitterte Bruchkanten und schräg einfallende Gesteinsschichten.
        p=d/(sum(abs(t)**4.4 for t in d)**(1/4.4))
        q=p+seed
        joints=abs(noise.noise(q*2.6,noise_basis='PERLIN_NEW'))
        layer=p.z-.17*p.x+.19*p.y
        distortion=noise.fractal(q*2.4,.75,2.1,4,noise_basis='PERLIN_NEW')
        out=p*(.92+.19*distortion+.13*joints)
        out.x+=.165*layer+.045*sin(20*layer+distortion*.91)
        out.y+=.087*layer
        out.z-=.18*abs(out.x)+.067*noise.noise(q*5.)
        out.z+=.13*max(0.,out.z)**3
        vert.co=Vector([out[j]*radius[j] for j in range(3)])
    bm.verts.index_update()
    bm.normal_update()
    o=mesh("Gneisblock %02d"%idx,[v.co[:] for v in bm.verts],[[v.index for v in f.verts] for f in bm.faces],random.choice([0x98989b,0x93918c,0x878684,0xaaa799]),16,0,.14,True)
    o.location=offset
    o.rotation_euler=ang
    bm.free()

for j in range(3):
    group(["Felsband","Felskanzel","Findlinge"][j],(-23+j*11,7,0))
    n=6 if j<2 else 4
    for i in range(n):
        rad=random.uniform(.56,1.25) if i else 1.65
        rx=rad*random.uniform(.66,1.16)
        ry=rad*random.uniform(.76,1.36)
        rz=rad*[1.,1.39,.56][j]*random.uniform(.67,1.3)
        p=(random.uniform(-1.3,1.3) if i else 0.,random.uniform(-2.2,2.2) if i else 0.,rz*.22-.15)
        crag(1+i+j*12,p,(rx,ry,rz),(random.uniform(-.45,.32),-.17+.3*j,random.uniform(-.51,.59)),4 if i==0 else 3)

group("Panoramagondel",(3.4,0.,5.))
navy=0x202431
red=0xc22916
metal=0xa7adb3
frost=0xe6edf2
glass=0x244963
# Bezugspunkt der Gondel ist die Seilklemme.
def ring(z,sx,sy,h,c,gloss=.42,kind=0):
    box("Kabinenrahmen",(0,0,z),(sx,sy,h),c,min(.07,h*.4),gloss,kind)
ring(-3.55,2.18,1.8,.21,navy)
ring(-3.31,2.34,1.93,.36,red)
ring(-3.06,2.36,1.97,.2,red)
ring(-2.96,2.38,1.99,.062,metal)
ring(-2.34,2.31,1.92,1.21,glass,.84,17)
ring(-1.705,2.35,1.95,.104,navy)
ring(-1.585,2.37,1.97,.15,red)
ring(-1.48,2.25,1.88,.085,frost,.1,14)
for side in [-1,1]:
    for x in [-1.12,-.57,0.,.57,1.12]:
        box("Fenstersteg",(x,.961*side,-2.337),(.052,.055,1.265),navy,.009)
    for y in [-.914,-.25,.25,.914]:
        box("Frontsteg",(1.146*side,y,-2.337),(.051,.054,1.265),navy,.008)
    for x in [-.57,.57]:
        box("Türfuge",(x,.974*side,-3.22),(.031,.032,.5),navy)
    for z in [-2.84,-2.54]:
        tube("Laufleiste",(-1.08,side*1.,z),(1.08,side*1.,z),.015,metal)
    tube("Dachrahmen",(-.98,.61*side,-1.408),(.98,.61*side,-1.408),.043,metal)
    box("Kabinenaufhängung",(0.,.51*side,-1.334),(.49,.27,.11),navy,.033)
    tube("Tragbock",(0,side*.54,-1.36),(0,side*.32,-.96),.066,metal)
    tube("Heberarm",(0,side*.32,-.96),(0,.08,-.32),.072,metal)
tube("Gelenk",(0,.08,-.32),(0,0,-.061),.071,navy)
box("Seilklemme",(0,0,0),(.72,.22,.21),0x414951,.047)
for x in [-.28,.28]:
    tube("Rolle",(x,-.15,.016),(x,.15,.016),.096,metal,12)

group("Seilbahnstütze",(10,0,13.))
tube("Konische Stütze",(0,0,-26.),(0,0,-1.03),.66,0x777e81,16,.33)
for z in [-17.,-10.,-3.1,-2.87]:
    tube("Muffe",(0,0,z),(0,0,z+.155),.50+.012*abs(z),0x535f68,16)
for k in [-1,1]:
    tube("Leiterwange",(-.71,k*.207,-21.),(-.71,k*.207,.39),.024,metal)
for i in range(62):
    z=.35-i*.324
    tube("Sprosse",(-.71,-.21,z),(-.71,.21,z),.015,metal,5)
box("Stationskopf",(0,0,-.554),(.77,6.21,.66),0x485660,.028)
for k in [-1,1]:
    tube("Diagonalstrebe",(0,0,-3.5),(0,k*2.43,-.68),.113,0x69757a,8)
    box("Wartungssteg",(0,k*1.66,.08),(4.5,.81,.115),0x535960)
    for x in [-2.19,0.,2.19]:
        tube("Geländerstütze",(x,k*1.29,.1),(x,k*1.29,1.01),.023,0xd78f19)
    for z in [.54,1.01]:
        tube("Handlauf",(-2.2,k*1.29,z),(2.2,k*1.29,z),.021,0xd78f19)
    y=k*2.56
    box("Rollenbatterie",(0,y,-.55),(5.4,.24,.25),0x4c5559)
    for j in range(8):
        x=(j-3.5)*.686
        tube("Seilscheibe",(x,y-.135,-.27),(x,y+.135,-.27),.276,0x242836,12)
        tube("Radnabe",(x,y-.156,-.27),(x,y+.156,-.27),.171,0x839497,10)

# Die Laufzeit lädt nur das ausgewertete Dreiecksnetz, ohne Blender-Datenblöcke.
bpy.context.view_layer.update()
dg=bpy.context.evaluated_depsgraph_get()
with (base.parent.parent/'assets'/'gebirge.bin').open('wb') as stream:
    for coll,move in groups:
        vertices=[];triangles=[];lookup={}
        for obj in coll.objects:
            ev=obj.evaluated_get(dg)
            geo=ev.to_mesh()
            geo.calc_loop_triangles()
            world=obj.matrix_world
            transform=world.to_3x3().inverted_safe().transposed()
            for tri in geo.loop_triangles:
                for li in tri.loops:
                    corner=geo.loops[li]
                    n=(transform@geo.corner_normals[li].vector).normalized()
                    p=world@geo.vertices[corner.vertex_index].co
                    key=(p.x,p.z,-p.y,n.x,n.z,-n.y,*obj['rgb'],obj['gloss'],obj['kind'])
                    if key not in lookup:
                        lookup[key]=len(vertices)
                        vertices.append(key)
                    triangles.append(lookup[key])
            ev.to_mesh_clear()
        print(coll.name,len(vertices),len(triangles)//3,flush=True)
        stream.write(struct.pack('<2I',len(vertices),len(triangles)))
        for v in vertices:stream.write(struct.pack('<11f',*v))
        stream.write(struct.pack('<%dI'%len(triangles),*triangles))
for coll,move in groups:
    for o in coll.objects:o.location+=move
bpy.ops.object.light_add(type='SUN',location=(0,0,25))
bpy.context.object.rotation_euler=(.88,-.4,-.54)
bpy.context.object.data.energy=3
bpy.ops.object.camera_add(location=(10,-26,12))
scene.camera=bpy.context.object
scene.camera.rotation_euler=(Vector((2,0,3))-scene.camera.location).to_track_quat('-Z','Y').to_euler()
bpy.context.preferences.filepaths.save_version=0
bpy.ops.wm.save_as_mainfile(filepath=str(base/'Gebirge.blend'),compress=True)

