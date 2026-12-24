"""Einzelstart. Mit blender --background --factory-startup --python starthaus.py bauen.

Die einzelne Startspur öffnet sich zum Tal (+Y). Die Schilder, die Uhr
und die bewegliche Zeitnahme setzt das Spiel ein. Maße in Metern, Nullpunkt
zwischen den Bindungen. Die Schneedecke der Piste folgt dem Hang im Spiel.
"""
import random
import sys
from collections import defaultdict
from math import sin
from pathlib import Path

import bpy
from mathutils import Vector

ART = Path(__file__).resolve().parent
sys.path.insert(0, str(ART))
sys.dont_write_bytecode = True
import huette as h
from huette import box, beam, pole, group, rgb, varied, slab, METAL, LIGHT
from export import write

h.name = 'Einzelstart'
h.rng = rng = random.Random(19053)
h.scene_setup()
h.model.name = 'Einzelstart'
h.parts = defaultdict(h.Part)
h.reset()

# Blick von der Piste. Die horizontale Bildkoordinate u läuft entgegen X.
snow, pearl, stone, grey, alloy, charcoal, black, lamp, cloth, edge, wood = map(
    rgb, (0xfcfcff, 0xeff1f4, 0xced3db, 0x959eaa, 0x696e77, 0x24262e,
          0x10141b, 0xfff8ea, 0xb41120, 0x761321, 0x96674b))


def strip(u0, u1, z, v0, v1, top, y, depth, color, kind=0):
    """Trapezförmiges Segment der durchgehenden, schrägen Laibung."""
    cross = [(u0, z), (v0, top), (v1, top), (u1, z)]
    vertices = [(-u, d, k) for d in (y-depth, y) for u, k in cross]
    faces = [(3, 2, 1, 0), (4, 5, 6, 7)]
    faces += [(i, (i+1) % 4, (i+1) % 4+4, i+4) for i in range(4)]
    h.part.shape(vertices, [tuple(reversed(f)) for f in faces], kind, color)


def room():
    group('01  |  Einzelstart und rückwärtiger Zugang')
    # Die Wände enden seitlich außerhalb des freien Starthangs. Unter
    # den Bindungen und den Stöcken läuft der Schnee ohne Schwelle durch.
    for side in (-1, 1):
        box((side*3.99, -3.2, 1.38), (.31, 5.94, 3.64), pearl, 0)
        box((side*3.81, -3.2, .18), (.108, 5.94, .388), stone, 0)
        box((side*2.554, -5.57, 1.50), (3.17, .35, 3.38), pearl, 0)
        box((side*2.49, -5.37, .15), (3.06, .084, .39), stone, 0)
        box((side*.951, -5.49, 1.07), (.078, .395, 2.162), alloy, METAL)
        box((side*.957, -6.86, 1.07), (.084, 2.36, 2.2), charcoal, 0)
        box((side*3.82, -2.9, 2.71), (.1, 5.23, .052), lamp, LIGHT)
        for j in range(7):
            box((side*3.83, -.54-.79*j, 1.546), (.035, .018, 2.39), stone, METAL)
    box((0, -5.56, 2.65), (2.18, .38, 1.07), pearl, 0)
    box((0, -5.52, 2.126), (1.977, .46, .085), alloy, METAL)
    box((0, -7.484, .934), (2.101, .26, 2.571), black, 0)
    box((0, -6.398, 2.119), (1.948, 1.853, .16), charcoal, METAL)
    box((0, -6.055, 2.029), (1.287, .056, .021), lamp, LIGHT)
    for j in range(25):
        box((-.876+j*.073, -7.31, 1.035), (.053, .067, 2.11),
            varied(wood, .30, .49))
    group('02  |  Decke und Lichtbänder')
    box((0, -3.34, 3.29), (8.47, 6.18, .30), pearl, 0)
    for j in range(6):
        box((0, -.79-j*.965, 3.108), (7.717, .957, .075), varied(pearl,.91,1.), 0)
    for x in (-2.28, 2.28):
        box((x, -2.71, 3.051), (.18, 5.17, .067), alloy, METAL)
        box((x, -2.71, 3.012), (.133, 5.11, .018), lamp, LIGHT)
    box((0, .057, 3.04), (6.11, .133, .038), lamp, LIGHT)


def portal():
    group('03  |  Rote Rennbespannung')
    # Freistehende Blende. Die hintere Verstrebung bleibt an den
    # Seiten sichtbar. Die Startöffnung ist zum Tal leicht ausgeweitet.
    for side in (-1, 1):
        for x in (4.11, 5.844, 7.588):
            for y in (-.26, -.55):
                pole((side*x, y, -.68), (side*x, y, 4.77), .035, alloy, METAL)
            for i in range(8):
                beam((side*x, -.51, i*.588), (side*x, -.26, (i+1)*.588), .029, .028, alloy, METAL)
            beam((side*x, -.54, 4.13), (side*x, -3.1, -.15), .058, .06, alloy, METAL)
        box((side*5.859, -.102, 2.069), (3.66, .072, 5.526), cloth, 0)
        box((side*7.673, -.137, 2.068), (.056, .15, 5.55), edge, METAL)
    box((0, -.10, 3.917), (8.08, .08, 1.833), cloth, 0)
    box((0, -.154, 4.818), (15.42, .20, .068), edge, METAL)
    box((0, -3.45, 3.55), (8.53, 6.19, .23), charcoal, METAL)
    slab(0, -3.45, 3.666, 8.53, 5.956, .154)
    for i in range(14):
        slab(-7.15+i*1.1, -.136, 4.853, 1.11, .253, .04+.04*sin(.8*i)**2)
    group('04  |  Weiße, gerundete Portalverkleidung')
    # Eine weiche Ecke links oben und rechts unten wie beim Rennaufbau.
    def bounds(z):
        lift = max(0., z-2.27)/.74
        foot = max(0., .80-z)/.8
        return (-3.82+.42*z+.45*lift**3, 2.54+.42*z-.49*foot**3)
    steps = [-.67,0.] + [i*.08 for i in range(1,11)] + [2.27+i*.074 for i in range(11)]
    for z,b in zip(steps,steps[1:]):
        l,r = bounds(max(0,z))
        ll,rr = bounds(b)
        strip(-4.085,l,z,-4.085,ll,b,-.057,.068,cloth)
        strip(r,4.085,z,rr,4.085,b,-.057,.068,cloth)
        # Breitere rechte Wange nimmt die Veranstaltungsmarke auf.
        strip(l-.412,l,z,ll-.412,ll,b,.32,.412,snow)
        strip(r,r+1.50,z,rr,rr+1.50,b,.32,.412,snow)
        strip(l-.014,l+.035,z,ll-.014,ll+.035,b,.281,.444,pearl)
        strip(r-.035,r+.014,z,rr-.035,rr+.014,b,.281,.444,pearl)
    l,r = bounds(3.01)
    strip(l-.412,r+1.50,3.01,l-.29,r+1.61,3.315,.32,.45,snow)
    # Obere Ausrundung außen bis zum waagerechten Sturz.
    for i in range(10):
        z,b=2.27+i*.074,2.27+(i+1)*.074
        a,c=bounds(z)[0],bounds(b)[0]
        strip(-4.085+.42*z,a-.407,z,-4.085+.42*b,c-.407,b,.318,.398,snow)
    strip(-4.085+.42*3.01,l-.405,3.01,-2.36,l-.281,3.315,.318,.398,snow)
    for i in range(13):
        slab(2.03-.582*i,.097,3.318,.601,.445,.024+.067*sin(1.7*i)**4)


room()
portal()
h.make_objects()
cam = h.scene.camera
cam.location = (1.44, 13.41, 1.03)
cam.rotation_euler = (Vector((.12, .4, 1.88))-cam.location).to_track_quat('-Z', 'Y').to_euler()
cam.data.lens = 35
h.scene.render.threads = 1
h.scene.render.filepath = '//Starthaus.png'
bpy.ops.wm.save_as_mainfile(filepath=str(ART/'Starthaus.blend'), compress=True)
write(h.model, h.DATA/'starthaus.bin')
