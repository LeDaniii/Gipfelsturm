"""Blender 5.3: blender -b --factory-startup --python fichten.py -- [preview]

Die Astinstanzen in den vier Sammlungen bleiben im Blend einzeln editierbar.
Die 3D-Spielebene verwendet dieselben Positionen, Winkel und Längen.
"""
import bpy, math, sys, struct, random
from mathutils import Vector as V
from math import sin, cos, pi, tau
from pathlib import Path

DIR = Path(__file__).resolve().parent
ASSETS = DIR.parent.parent / 'assets'
PREVIEW = 'preview' in sys.argv
random.seed(4839)
R = random.uniform
UP = V((0,0,1))
X = V((1,0,0))
Y = V((0,1,0))
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.render.engine = 'CYCLES'
settings = bpy.context.preferences.addons['cycles'].preferences
settings.compute_device_type = 'OPTIX'
settings.refresh_devices()
for device in settings.devices:
    device.use = device.type == 'OPTIX'
if any(d.use for d in settings.devices):
    scene.cycles.device = 'GPU'
scene.cycles.samples = 24 if PREVIEW else 96
scene.cycles.max_bounces = 2
scene.cycles.diffuse_bounces = 1
scene.cycles.use_denoising = False
scene.cycles.use_adaptive_sampling = False
scene.render.film_transparent = not PREVIEW
scene.render.image_settings.file_format = 'PNG'
scene.render.image_settings.color_mode = 'RGBA'
scene.render.resolution_percentage = 38 if PREVIEW else 100
scene.view_settings.view_transform = 'AgX'
scene.view_settings.look = 'AgX - Medium High Contrast'
scene.world = bpy.data.worlds.new('Gletscherhimmel')
scene.world.use_nodes = True
world = scene.world.node_tree.nodes.get('Background')
world.inputs[0].default_value = (.49,.675,1.,1.)
world.inputs[1].default_value = 1.18
sun = bpy.data.lights.new('Wintersonne',type='SUN')
sun.energy = 4.65
sun.angle = .095
sun.color = (1,.872,.706)
light = bpy.data.objects.new('Wintersonne',sun)
scene.collection.objects.link(light)
light.location = (-12,3,18)
light.rotation_euler = V((.74,-.09,-.78)).to_track_quat('-Z','Y').to_euler()
cam = bpy.data.cameras.new('Orthografische Waldansicht')
cam.type = 'ORTHO'
scene.camera = bpy.data.objects.new('Waldkamera',cam)
scene.collection.objects.link(scene.camera)
scene.camera.rotation_euler = (pi/2,0,0)

def matte(name,color):
    m = bpy.data.materials.new(name)
    m.diffuse_color = (*color,1)
    m.use_nodes = True
    tree = m.node_tree
    tree.nodes.clear()
    b = tree.nodes.new('ShaderNodeBsdfDiffuse')
    b.inputs[0].default_value = (*color,1)
    b.inputs[1].default_value = .28
    tree.links.new(b.outputs[0],tree.nodes.new('ShaderNodeOutputMaterial').inputs[0])
    return m

palette = [
    matte('Borke',(.115,.065,.037)), matte('Jungtrieb',(.136,.071,.031)),
    matte('Fichte dunkel',(.019,.048,.024)), matte('Fichte',(.036,.105,.051)),
    matte('Maigrün',(.068,.135,.056)), matte('Blaufichte',(.038,.097,.083)),
    matte('Pulverschnee',(.94,.963,.988)), matte('Eiskruste',(.76,.824,.9)),
]

class Mesh:
    def __init__(self):
        self.v, self.f, self.m = [],[],[]

    def shoot(self, nodes, radii, material, sides=6, rough=0.):
        for i,(p,r) in enumerate(zip(nodes,radii)):
            along = (nodes[min(i+1,len(nodes)-1)] - nodes[max(0,i-1)]).normalized()
            side = along.cross(UP if abs(along.z)<.94 else X).normalized()
            normal = along.cross(side)
            n = len(self.v)
            for j in range(sides):
                a = j*tau/sides
                self.v.append(p+(side*cos(a)+normal*sin(a))*(r*R(1-rough,1+rough)))
                if i:
                    k,l = n+j,n+(j+1)%sides
                    self.f.append((k-sides,l-sides,l,k))
                    self.m.append(material)

    def powder(self,a,b,width,h,mat=6):
        # Gestauchte, ausgefranste Schneeauflagen entlang der gebogenen Zweige.
        d = (b-a).normalized()
        side = d.cross(UP).normalized()
        normal = side.cross(d)
        bulge = R(.02,.21)
        for i,t in enumerate([0,.09,.26,.48,.68,.89,1]):
            n = len(self.v)
            e = [.04,.64,.92,1,.95,.73,.11][i]*R(.89,1.14)
            p = a.lerp(b,t) + normal*(sin(pi*t)*h*bulge)
            for j in range(8):
                q = tau*j/8
                delta = side*(cos(q)*width)+normal*(sin(q)*h*(1.15 if j<4 else .61))
                self.v.append(p+delta*e*R(.79,1.21))
                if i:
                    k,l = n+j,n+(j+1)%8
                    self.f.append((k-8,k,l,l-8))
                    self.m.append(mat)

    def spray(self,p,d,radius,mat):
        # Einzelne Nadelbüschel mit wechselnder Drehrichtung am Jahrestrieb.
        side = d.cross(UP).normalized()
        along = d.normalized()
        norm = side.cross(along)
        start = R(0,6)
        for i in range(44):
            t = i/44
            q = start+i*2.39996
            outer = side*cos(q)+norm*sin(q)
            thick = (norm*cos(q)-side*sin(q))*radius*R(.09,.24)
            a = p+d*t
            length = radius*(1-.41*t)*R(.7,1.18)
            b = a + (outer+along*R(.4,1.52))*length
            n = len(self.v)
            self.v.extend((a-thick,a+thick,b))
            self.f.append((n,n+1,n+2))
            self.m.append(mat)

    def data(self,name):
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata(self.v,[],self.f)
        for m in palette:
            mesh.materials.append(m)
        mesh.polygons.foreach_set('material_index',self.m)
        mesh.polygons.foreach_set('use_smooth',[True]*len(self.f))
        mesh.update()
        return mesh

def bough(idx):
    # Grundlänge ca. 2,7 m. Das Gewicht der Altschneedecke zieht die
    # Zweige nach unten, die frischen Spitzen wachsen zum Licht.
    mesh = Mesh()
    snow = [.89,.34,.68,.96][idx]
    bend = [.42,.24,.50,.29][idx]
    curve = R(-.14,.14)
    def stem(t):
        return V((2.55*t,curve*sin(t*4),-bend*(1-(1-t)**3)+.21*t**6))
    mesh.shoot([stem(i/16) for i in range(17)],[.045*(1-i/17)**.9 for i in range(17)],0,7,.1)
    for i in range(43):
        side = -1 if i%2 else 1
        t = .092 + i*.0208 + R(-.007,.007)
        a = stem(t)
        spread = R(.53,1.08)*(1-t)**.56
        y = Y*side
        tip = X*R(.57,1.01)+y*R(.60,1.1)
        drop = R(.04,.48) if i%5 else R(.41,.78)
        if i%7 == 0:
            tip = X*.57 + y*.19
            drop = -.15
        def branch(k):
            return a + spread*(tip*k+UP*(-drop*k+.2*(k**5-k)))
        mesh.shoot([branch(k/6) for k in range(7)],[.016*(1-k/7) for k in range(7)],1,4)
        loaded = R(0,1)<snow
        for j in range(13):
            k = j/14+.064
            p = branch(k)
            dir = tip.normalized()
            cross = V((-dir.y,dir.x,0))*(-1 if j%2 else 1)
            length = (.155+.16*spread)*(1-.42*k)*R(.74,1.3)
            d = (dir*.83+cross*R(.28,.99)+UP*R(-1.19,.65))*length
            if j == 12: d = (dir+UP*.45)*length
            color = random.choice([2,3,3,4,5 if idx==2 else 3])
            mesh.shoot([p,p+d],[.009,.003],color,3)
            mesh.spray(p,d,.048,color)
            for sign in (-1,1):
                start = p+d*R(.14,.61)
                end = (d*.31+cross*(length*sign*.42)+UP*R(-.12,.07))
                mesh.spray(start,end,.034,color)
            if loaded and R(0,1) < .75*snow and d.z>-.10:
                mesh.powder(p+UP*.04,p+d*.86+UP*.043,R(.032,.079),R(.035,.07))
        if loaded:
            size = R(.54,1.14)*(.53+.52*snow)
            for k in range(3):
                p = branch(k*.32)+UP*.044
                q = branch(k*.32+.35)+UP*.064
                mesh.powder(p,q,R(.084,.17)*size,R(.081,.16)*size)
    for i in range(14):
        if R(0,1)<snow+.09:
            mesh.powder(stem(i/14)+UP*.068,stem((i+1.6)/14)+UP*.07,R(.088,.19),R(.08,.16))
    return mesh.data(['Raureif','Windseite','Blaufichte','Neuschnee'][idx])

branches = [bough(i) for i in range(4)]
def add(collection,mesh,p,name):
    ob = bpy.data.objects.new(name,mesh)
    collection.objects.link(ob)
    ob.location = p
    return ob

def render(name,w,h,location,width):
    cam.ortho_scale = width
    scene.camera.location = location
    scene.render.resolution_x = w
    scene.render.resolution_y = h
    scene.render.filepath = str((DIR if PREVIEW else ASSETS)/(name+'.png'))
    bpy.ops.render.render(write_still=True)

atlas = bpy.data.collections.new('Astansichten für die Nahaufnahme')
scene.collection.children.link(atlas)
for i,mesh in enumerate(branches):
    add(atlas,mesh,(i*3.2+.11,0,1.6),'Von oben').rotation_euler = (pi/2,0,0)
    add(atlas,mesh,(i*3.2+.11,0,-1.6),'Von der Seite')
render('wald_astes',2048,1024,(6.4,-12,0),12.8)
atlas.hide_render = True
atlas.hide_viewport = True

layout = bytearray()
for i,(whorls,base,girth,fall,weights) in enumerate([
    (22,.123,1.,.24,[5,1,3,5]),(24,.216,.79,.34,[1,15,2,1]),
    (27,.119,.83,.44,[1,2,6,2]),(18,.146,1.08,.22,[3,1,2,8])]):
    coll = bpy.data.collections.new(['Zirbenhang','Wetterfichte','Kammfichte','Waldrand'][i])
    scene.collection.children.link(coll)
    center = (i-1.5)*7.2
    bark = Mesh()
    bark.shoot([UP*(j*.7) for j in range(21)],[(.194*(1-j/21))*(1.47 if j==0 else 1) for j in range(21)],0,12,.14)
    for j in range(21):
        a = 2.4*j
        axis = V((sin(a),cos(a),0))
        p = UP*R(.31,base*15.)
        bark.shoot([p,p+axis*.20,p+axis*R(.23,.52)-UP*R(-.12,.25)],[.044,.033,.009],0,5,.15)
    add(coll,bark.data('Stamm'),(center,0,0),'Stamm')
    packed = []
    for j in range(whorls+1):
        t = j/(whorls+.38)
        z = base + (.992-base)*t
        arms = random.randint(6,9)
        phase = j*2.39996 + R(-.29,.29)
        length = max(.085,(1-t)**.70)*(1-.16*math.exp(-t*18))*girth
        for arm in range(arms+3):
            kind = random.choices(range(4),weights=weights)[0]
            angle = phase + arm*tau/arms + R(-.27,.27)
            scale = length*R(.8,1.14)
            pitch = fall*(1-t) - .59*t**3 + R(-.125,.17)
            height = z+R(-.017,.017)*(1-t*.58)
            if arm>=arms:
                angle += .46
                scale *= R(.38,.72)
                height += .019 if j!=whorls else .004
                pitch -= .17
            roll = R(-.34,.34)
            ob = add(coll,branches[kind],(center,0,height*14),'Ast')
            ob.scale = (scale,scale,scale)
            ob.rotation_euler = (roll,pitch,angle)
            packed.append(struct.pack('<B5f',kind,height,scale/14,roll,pitch,angle))
    for j in range(17):
        height = .826+j*.010
        scale = (.109-.003*j)
        angle = j*2.39996
        ob = add(coll,branches[i],(center,0,height*14),'Gipfeltrieb')
        ob.scale = (scale,scale,scale)
        ob.rotation_euler = (0,-1.,angle)
        packed.append(struct.pack('<B5f',i,height,scale/14,0,-1.,angle))
    print(coll.name, len(packed),'Äste')
    layout.extend(struct.pack('<H',len(packed)))
    layout.extend(b''.join(packed))

if not PREVIEW:
    (ASSETS/'wald.bin').write_bytes(layout)
render('wald',4096,2048,(0,-25,7.06),28.8)
if not PREVIEW:
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=str(DIR/'Alpenwald.blend'),compress=True)
