"""Blender-Export für bearbeitete Modelle:
blender --background Fichtenalm.blend --python export.py
"""
from mathutils import Vector
from mathutils.bvhtree import BVHTree
from pathlib import Path
import math
import struct
import bpy

# Gleichmäßig über die Halbkugel verteilte Richtungen mit Kosinusgewicht.
rays=[]
for j in range(16):
    r=math.sqrt((j+.5)/16)
    rays.append((math.cos(j*2.399963)*r,math.sin(j*2.399963)*r,math.sqrt(1.-r*r)))

def occlusion(bvh,p,n):
    u=n.orthogonal().normalized()
    v=n.cross(u)
    amount=0
    for a,b,c in rays:
        distance=bvh.ray_cast(p,u*a+v*b+n*c,1.43)[3]
        if distance is not None:
            amount+=(1.-distance/1.43)**2
    return 1.-.505*amount/len(rays)

def write(model,path):
    objects=[o for o in model.all_objects if o.type=='MESH' and not o.hide_render]
    coords=[]
    faces=[]
    for o in objects:
        base=len(coords)
        coords.extend(o.matrix_world @ v.co for v in o.data.vertices)
        faces.extend([base+i for i in f.vertices] for f in o.data.polygons)
    bvh=BVHTree.FromPolygons(coords,faces)
    indices=[]
    verts={}
    for o in objects:
        m=o.data
        m.calc_loop_triangles()
        world=o.matrix_world
        normals=world.to_3x3().inverted().transposed()
        color=m.color_attributes['Farbe'].data
        uv=m.uv_layers['Holz'].data
        mapping={}
        smoothed={}
        for f in m.polygons:
            kind=f.material_index
            for j in f.loop_indices:
                vi=m.loops[j].vertex_index
                if f.use_smooth and vi in smoothed:
                    mapping[j]=smoothed[vi]
                    continue
                p=world @ m.vertices[vi].co
                n=(normals @ m.corner_normals[j].vector).normalized()
                inward=world @ f.center-p
                ao=1.
                if kind not in [3,6]:
                    probe=p+n*.016+inward.normalized()*min(.054,inward.length*.42)
                    ao=occlusion(bvh,probe,n)
                c=color[j].color_srgb
                # 18 Bytes: Position in mm, Normale, Farbe, Material, Reserve, UV.
                key=struct.pack('<3h3b4Bx2h',
                                *(round(q*1000) for q in (p.x,p.z,-p.y)),
                                *(round(q*127) for q in (n.x,n.z,-n.y)),
                                *(min(255,round(q*ao*255)) for q in c[:3]),kind,
                                *(round(q*2048) for q in uv[j].uv))
                mapping[j]=verts.setdefault(key,len(verts))
                if f.use_smooth:
                    smoothed[vi]=mapping[j]
        for tri in m.loop_triangles:
            indices.extend(mapping[j] for j in tri.loops)
    print(path.name,'Eckpunkte:',len(verts),'Dreiecke:',len(indices)//3,flush=True)
    assert 0<len(verts)<=60000
    path.write_bytes(struct.pack('<II',len(verts),len(indices))+b''.join(verts)+
                     struct.pack('<%dH'%len(indices),*indices))

if __name__=='__main__':
    path=Path(bpy.data.filepath)
    variant={'Fichtenalm':0,'Sonnenkogel':1}[path.stem]
    write(bpy.data.collections['Almhütte'],path.parents[2]/'assets'/f'huette-{variant}.bin')
