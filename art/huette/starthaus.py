"""Startanlage der Streif. In Blender ausführen, +Y zeigt ins Tal."""
import bpy
import sys
import random
from collections import defaultdict
from pathlib import Path
from math import sin, cos, tau
from mathutils import Vector

ART=Path(__file__).resolve().parent
sys.path.insert(0,str(ART))
sys.dont_write_bytecode=True
import huette as h
from huette import box, beam, pole, group, rgb, varied, slab, WOOD, METAL, PAINT, LIGHT, GLASS
from export import write

h.name='Starthaus'
h.rng=random.Random(38491)
h.scene_setup()
h.model.name='Starthaus'
h.parts=defaultdict(h.Part)
h.reset()
dark,timber,honey,iron,zinc,glass,lamp,red,navy,white=map(rgb,
    (0x553321,0xa96a3d,0xda9b59,0x263344,0x87909b,0x235074,0xffcb76,0xe7391d,0x0c2b47,0xf2eee3))
rng=h.rng
group('01  |  Stützen und Kopfstreben')
for sign in [-1,1]:
    for y in [-4.26,-1.62,1.63]:
        for dx in [5.63,8.05]:
            x=sign*dx
            box((x,y,1.26),(.30,.31,5.4),timber)
            box((x,y,-y*.46+.16),(.324,.338,.49),iron,METAL)
            box((x,y,3.045),(.38,.39,.18),dark)
            if dx==5.63:
                beam((x,y,2.1),(x-sign*.86,y,3.27),.215,.185,honey)
                for z in [2.12,2.32,2.87]:
                    pole((x,y+.14,z),(x,y+.18,z),.044,iron,METAL)
    for dx in [5.64,8.04]:
        box((sign*dx,-1.53,3.41),(.31,7.24,.37),timber)
    for y in [-3.91,.54]:
        beam((5.63*sign,y,2.18),(5.63*sign,y+.97,3.26),.17,.17,timber)

group('02  |  Zeitnahme und Glasfronten')
for sign in [-1,1]:
    x=6.85*sign
    box((x,-1.48,-.56),(2.38,6.42,2.13),dark)
    for j in range(10):
        box((x,1.79,-1.24+j*.16),(2.16,.145,.154),varied(timber))
    for j in range(5):
        box((x,1.79,2.50+j*.16),(2.16,.145,.154),varied(timber))
    for dx in [-1.108,1.108]:
        for j in range(15):
            yy=-4.41+j*.413
            box((x+dx,yy,1.21),(.13,.402,4.87),varied(timber))
    for dx in [-.67,0,.67]:
        box((x+dx,1.715,1.395),(.65,.093,1.96),glass,GLASS)
        box((x+dx,1.793,2.17),(.61,.04,.05),honey)
        box((x+dx,1.792,2.27),(.51,.035,.034),lamp,LIGHT)
    for dx in [-1,-.333,.333,1]:
        box((x+dx,1.81,1.395),(.083,.138,2.07),dark)
        box((x+dx,1.885,1.395),(.031,.01,2.00),honey)
    for z in [.38,2.39]:
        box((x,1.82,z),(2.19,.25,.135),honey)
    slab(x,1.94,.449,2.21,.34,.116)
    box((sign*5.57,.96,.535),(.26,2.12,2.25),navy,METAL)
    for j in range(3):
        box((sign*5.428,.96,.52+.175*j),(.038,2.13,.09),red if j!=1 else white,METAL)
    for j in range(5):
        box((sign*5.69,-2.61+j*.49,2.06),(.15,.475,2.65),varied(honey))
    # Außen am Portal gepolsterte Pfosten.
    for dx in [5.60,8.06]:
        box((sign*dx,1.756,.18),(.43,.45,2.43),navy,METAL)
        for z,c in [(-.59,red),(-.39,white),(1.24,red)]:
            box((sign*dx,1.756,z),(.442,.462,.137),c,METAL)
        slab(sign*dx,1.78,1.396,.456,.49,.09)
group('03  |  Rückwand und Licht')
for j in range(15):
    box((0,-4.48,1.54+j*.148),(11.07,.23,.144),varied(timber))
for j in range(-4,5):
    x=1.3*j
    box((x,-4.282,2.77),(.118,.18,2.08),dark)
for x in [-4.9,-2.6,0,2.6,4.9]:
    box((x,-1.39,3.197),(.133,5.21,.076),iron,METAL)
    box((x,-1.39,3.149),(.086,5.11,.031),lamp,LIGHT)
    box((x,-4.315,3.438),(.85,.08,.063),lamp,LIGHT)

group('04  |  Giebel und Dachstuhl')
for y in [-4.43,-2.79,-.56,1.72]:
    box((0,y,3.348),(16.64,.266,.342),timber)
    for sign in [-1,1]:
        beam((0,y,5.55),(sign*8.81,y,3.65),.23,.246,honey)
        beam((0,y,3.49),(sign*3.48,y,4.77),.183,.15,timber)
    box((0,y,4.43),(.232,.28,2.22),timber)
for j in range(12):
    width=min(16.29,(5.62-(3.56+j*.168))*9.26)
    box((0,1.88,3.56+j*.168),(width,.165,.161),varied(timber))
for sign in [-1,1]:
    beam((0,2.039,5.567),(sign*8.69,2.039,3.66),.192,.21,dark)
    for j in range(13):
        x=sign*(.39+j*.661)
        z=5.579-abs(x)*.215
        box((x,-1.37,z),(.169,8.37,.211),varied(timber))
        box((x,2.839,z),(.151,.049,.202),honey)
    beam((0,-1.38,5.748),(sign*8.89,-1.38,3.836),.165,8.41,dark)
    beam((0,2.843,5.757),(sign*8.89,2.843,3.845),.273,.19,honey)
    beam((0,2.942,5.798),(sign*8.89,2.942,3.886),.051,.051,dark)
    # Symmetrische Lüftungsschlitze am First.
    for j in range(4):
        x=sign*(.19+j*.236)
        box((x,1.98,5.126),(.135,.021,.34-j*.067),dark)

group('05  |  Schneedecke und Traufe')
for sign in [-1,1]:
    verts=[]
    faces=[]
    nx,ny=24,21
    for i in range(nx+1):
        for j in range(ny+1):
            x=8.99*i/nx
            y=-5.66+8.70*j/ny
            z=6.207-x*.215+.039*sin(x*3+y*2)+.034*cos(y*1.3)+rng.uniform(-.021,.021)
            if i==0: z=6.25
            verts.append((sign*x,y,z))
            if i and j:
                k=len(verts)-1
                face=[k-ny-2,k-1,k,k-ny-1]
                faces.append(face if sign==1 else face[::-1])
    for edge in [[i*(ny+1)+ny for i in range(nx+1)],list(range(nx*(ny+1),(nx+1)*(ny+1)))[::-1]]:
        last=None
        for k in edge:
            x,y,z=verts[k]
            ix=len(verts)
            verts.extend([(x*1.006,y+.044,z-.104),(x*1.002,y-.035,z-.331+rng.uniform(-.05,.05)),(x*.982,y-.235,z-.429)])
            if last is not None:
                for q in [[last,k,ix,ix-3],[ix-3,ix,ix+1,ix-2],[ix-2,ix+1,ix+2,ix-1]]:
                    faces.append(q if sign==1 else q[::-1])
            last=k
    h.part.shape(verts,faces,h.SNOW,h.snow,h.X,True)
    pole((sign*8.827,-5.62,3.618),(sign*8.827,2.85,3.618),.121,iron,METAL)
    for i in range(17):
        x=sign*rng.uniform(3.2,8.86)
        z=5.706-abs(x)*.215
        r=rng.uniform(.016,.05)
        verts=[(x+r*cos(a*tau/6),2.884+r*sin(a*tau/6),z) for a in range(6)]
        verts.append((x,2.894,z-rng.uniform(.13,.542)))
        h.part.shape(verts,[(j,6,(j+1)%6) for j in range(6)],GLASS,rgb(0x9ecaee),h.Z,True)
group('06  |  Rennportal')
box((0,2.12,3.341),(16.65,.302,1.32),iron,METAL)
for z in [2.681,4.001]:
    box((0,2.163,z),(16.72,.34,.054),zinc,METAL)
box((0,2.14,2.627),(11.34,.138,.045),lamp,LIGHT)
for sign in [-1,1]:
    x=sign*6.86
    box((x,1.99,-.01),(2.02,.105,.652),red,PAINT)
    # Rot-weiß-rote Blenden am Portal.
    for i in range(3):
        box((sign*(2.87+i*.207),2.31,3.34),(.187,.05,1.257),white if i==1 else red,METAL)
    for dx in [5.24,7.92]:
        for z in [2.71,3.979]:
            pole((dx*sign,2.318,z),(dx*sign,2.38,z),.027,zinc,METAL)

h.make_objects()
cam=h.scene.camera
cam.location=(3.,20.,2.34)
cam.rotation_euler=(Vector((0,.4,2.18))-cam.location).to_track_quat('-Z','Y').to_euler()
cam.data.lens=33
bpy.data.objects['Schneefeld'].rotation_euler.x=-.428
h.scene.render.filepath='//Starthaus.png'
bpy.ops.wm.save_as_mainfile(filepath=str(ART/'Starthaus.blend'),compress=True)
write(h.model,h.DATA/'starthaus.bin')
