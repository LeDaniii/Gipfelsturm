"""Blender 5.3: blender --background --factory-startup --python huette.py
Erzeugt zwei bearbeitbare Hütten, Kontrollbilder und kompakte Spielmodelle.
Koordinaten in Metern. X nach rechts, -Y zum Betrachter, Z nach oben.
"""
import bpy
import sys
import struct
import random
from math import cos, sin, sqrt, pi, tau
from mathutils import Vector, Matrix
from mathutils.bvhtree import BVHTree
from pathlib import Path
from collections import defaultdict

ART = Path(__file__).resolve().parent
DATA = ART.parent.parent / 'assets'
sys.path.insert(0, str(ART))
sys.dont_write_bytecode = True
import holz

def rgb(c):
    return Vector(((c >> n & 255) / 255. for n in (16, 8, 0)))

def varied(c, lo=.9, hi=1.09):
    return c * rng.uniform(lo,hi)

X, Y, Z = Vector((1,0,0)), Vector((0,1,0)), Vector((0,0,1))
WOOD, SNOW, GLASS, PAINT, METAL, LIGHT = range(1,7)
snow, ash, iron, trim, stone = map(rgb, (0xf9fcff, 0xbd905b, 0x332e2b, 0xf3dcab, 0x897e71))
grainfile = DATA / 'huette-holz.png'
if not grainfile.exists() or '--holz' in sys.argv:
    holz.make(grainfile)

def material(name, kind):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    nodes = mat.node_tree.nodes
    links = mat.node_tree.links
    bs = nodes.get('Principled BSDF')
    bs.inputs['Roughness'].default_value = {GLASS:.14, METAL:.36, SNOW:.83}.get(kind, .72)
    color = nodes.new("ShaderNodeVertexColor")
    color.layer_name = 'Farbe'
    color.location = (-750, 280)
    base = color.outputs['Color']
    if kind in (WOOD, PAINT):
        tex = nodes.new('ShaderNodeTexImage')
        tex.image = texture
        tex.location = (-900, -20)
        adjust = nodes.new('ShaderNodeMath')
        adjust.operation = 'MULTIPLY_ADD'
        adjust.inputs[1].default_value = 1.15
        adjust.inputs[2].default_value = .425
        adjust.location = (-570, -20)
        links.new(tex.outputs['Color'],adjust.inputs[0])
        mul = nodes.new('ShaderNodeMixRGB')
        mul.blend_type = 'MULTIPLY'
        mul.location = (-340,220)
        mul.inputs[0].default_value = 1.
        links.new(base, mul.inputs[1])
        links.new(adjust.outputs[0],mul.inputs[2])
        base = mul.outputs[0]
    if kind == LIGHT:
        links.new(base,bs.inputs['Emission Color'])
        bs.inputs['Emission Strength'].default_value = 1.5
    links.new(base,bs.inputs['Base Color'])
    return mat

class Part:
    def __init__(self):
        self.v, self.f, self.meta = [], [], []

    def shape(self, vertices, faces, kind, color, axis=X, smooth=False):
        offset = len(self.v)
        self.v.extend([origin + rot @ Vector(v) for v in vertices])
        u0, v0 = rng.random(), rng.random()
        for face in faces:
            self.f.append(tuple(i + offset for i in face))
            self.meta.append((kind, color, rot @ axis, u0, v0, smooth))

def group(name):
    global part
    part = parts[name]

def wall(side=0):
    global origin, rot
    rot = Matrix.Rotation(side * pi/2, 3, 'Z')
    origin = rot @ Vector((0,-(4.8 if side % 2 else 3.6),0))

def reset():
    global origin, rot
    origin, rot = Vector(), Matrix.Identity(3)

def prism(p, a, b, c, color, kind=WOOD):
    vec = [Vector(p) + a*(i-.5) + b*(j-.5) + c*(k-.5)
           for k in range(2) for j in range(2) for i in range(2)]
    faces = [(0,2,3,1),(4,5,7,6),(0,1,5,4),(1,3,7,5),(3,2,6,7),(2,0,4,6)]
    part.shape(vec, faces, kind, color, max((a,b,c), key=lambda q:q.length).normalized())

def box(p,size,c,k=WOOD):
    a,b,d = size
    prism(p,a*X,b*Y,d*Z,c,k)

def beam(a,b,w,d,color,kind=WOOD):
    u = Vector(b) - Vector(a)
    v = (Y if abs(u.normalized().y)<.9 else X).cross(u).normalized()
    prism(Vector(a)+u*.5,u,w*v,d*u.cross(v).normalized(),color,kind)

def pole(a,b,r,color,kind=WOOD,n=8,end=None):
    u = Vector(b)-Vector(a)
    v = u.orthogonal().normalized()
    w = u.normalized().cross(v)
    ring = [r*(cos(i*tau/n)*v+sin(i*tau/n)*w) for i in range(n)]
    verts = [Vector(p)+d for p in (a,b) for d in ring]
    fs = [(i,(i+1)%n,n+(i+1)%n,n+i) for i in range(n)]
    part.shape(verts,fs,kind,color,u.normalized(), True)
    part.shape(verts[:n], [tuple(reversed(range(n)))], kind, color)
    part.shape(verts[n:], [tuple(range(n))], kind, end if end is not None else color)

def slab(x, y, z, width, depth, h):
    # Leicht abgeschrägte Schneehauben auf Gesimsen und Brüstungen.
    v = []
    for a,b,c in [(0,0,0),(.009,.009,h*.43),(-.025,-.025,h)]:
        v.extend([(x+i*(width/2+a),y+j*(depth/2+b),z+c+rng.uniform(-.007,.007))
                  for i,j in [(-1,-1),(1,-1),(1,1),(-1,1)]])
    fs = [(8,9,10,11)]
    for j in [0,4]:
        fs.extend([(i+j,(i+1)%4+j,(i+1)%4+j+4,i+j+4) for i in range(4)])
    part.shape(v,fs,SNOW,snow,X,True)

def building():
    group('01  |  Bruchstein und Kalkputz')
    box((0,0,-3.64),(9.63,7.23,8.6),rgb(0x756f69),0)
    box((0,0,1.81),(9.6,7.2,2.38),rgb(0xe4d9bd) if variant == 0 else dark,0)
    for side in [0,-1,1,2]:
        wall(side)
        width = 9.6 if side%2==0 else 7.2
        for row in range(15 if side<=0 else 8):
            x = -width/2
            while x < width/2-.01:
                length = min(width/2 - x, rng.uniform(.53,1.26))
                w = length-.016 if length>.04 else .03
                c = Vector((x+length*.5,-.05,.49-.31*row))
                d = rng.uniform(.066,.099)
                course = []
                for j in [1,-1]:
                    h=.15 if j==1 else rng.uniform(.126,.15)
                    for a,b in [(-1,-1),(1,-1),(1,1),(-1,1)]:
                        course.append(c+Vector((w*.5*a,j*d,h*b+rng.uniform(-.011,.011))))
                part.shape(course,[(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)],0,varied(stone,.68,1.25))
                x += length
        box((0,-.045,.665),(width+.12,.18,.095),stone,0)
    reset()
    group('02  |  Blockbau und Giebel')
    box((0,0,4.35),(9.5,7.1,2.8),dark)
    for side in (0,-1,1,2):
        wall(side)
        gable = side%2 == 0
        w = 9.6 if gable else 7.2
        for i in range(-10 if variant else 0,26 if gable else 13):
            z = 2.98+i*.216
            if i>=13:
                radius = min(w/2, (8.5-z)/.51)
                if radius<.04: break
                box((0,0,z+.102),(2*radius,.19,.207),varied(timber))
            else:
                extra = .54 if (i%2==0)==gable else .18
                box((0,0,z+.102),(w+extra,.19,.207),varied(timber))
        box((0,-.07,2.93),(w+.4,.26,.23),dark)
        if not variant:
            for x in (-w/2+.055,w/2-.055):
                box((x,-.06,1.84),(.17,.18,2.28),varied(timber))
    reset()

def window(x,z,w,h,door=False,shutters=True,lit=False):
    # Lokaler Bezugspunkt ist die Fenstermitte.
    def b(u,y,t,a,d,f,c,k=WOOD):
        box((x+u,y,z+t),(a,d,f),c,k)
    b(0,-.121,0,w+.28,.08,h+.26,dark)
    if door:
        for i in range(6):
            b(w*((i+.5)/6-.5),-.18,0,w/6-.006,.07,h,varied(timber))
        for t in [-.82,.05,.84]:
            b(0,-.226,t,w,.048,.118,ash)
        b(.38,-.278,-.055,.16,.052,.045,rgb(0xb78b4b),METAL)
        gw,gh,dz = w-.19,h*.31,.45
    else:
        gw,gh,dz = w,h,0
    for i in (-1,1):
        b(i*(w/2+.038),-.209,0,.095,.134,h+.13,ash)
        b(0,-.21,i*(h/2+.055),w+.2,.14,.098,ash)
    # Unterschiedliche Helligkeit zwischen den einzelnen Scheiben.
    for half in [-1,1]:
        for row in ([-.25,.25] if door else [-1/3,0.,1/3]):
            c = varied(rgb(0xffb862) if lit else rgb(0x52768d),.79,1.04)
            b(half*gw*.25,-.224,dz+gh*row,gw*.5,.032,gh/(2 if door else 3),c,LIGHT if lit else GLASS)
    b(0,-.255,dz,.054,.04,gh+.012,trim)
    for t in ([-.16,.16] if not door else [0.]):
        b(0,-.254,dz+t*gh,gw,.038,.045,trim)
    if shutters:
        for i in [-1,1]:
            u = i*(w*.75+.142)
            for j in range(3):
                b(u+(j-1)*w/6,-.165,0,w/6-.006,.064,h+.05,varied(paint),PAINT)
            for t in [-1,1]:
                b(u,-.206,t*h*.355,w*.51,.04,.085,paint*.77,PAINT)
                b(u-i*w*.169,-.232,t*h*.355,w*.21,.02,.036,iron,METAL)
            if variant:
                beam((x+u-w*.19,-.211,z-h*.31),(x+u+w*.19,-.211,z+h*.31),.064,.04,paint*.83,PAINT)
            else:
                # Herzförmige Aussparung in den grünen Läden.
                profile=[(0.,-.076),(.065,.017),(.054,.055),(.03,.065),(0.,.042),(-.03,.065),(-.054,.055),(-.065,.017)]
                part.shape([(x+u+dx,-.199,z+h*.109+dy) for dx,dy in profile],[tuple(range(8))],0,rgb(0x231e14))
    if not door:
        b(0,-.235,-h/2-.09,w+.38,.34,.11,timber)
        slab(x,-.29,z-h/2-.045,w+.31,.255,.075)
    b(0,-.221,h/2+.14,w+.44,.32,.092,dark)
    if not door: slab(x,-.225,z+h/2+.18,w+.41,.32,.079)

def openings():
    for side in [0,-1,1,2]:
        wall(side)
        group('03  |  Fenster und Läden ' + ('Giebel','Ost','Berg','West')[side])
        for z in [1.73,4.32]:
            positions = [-3.02,0,3.02] if side%2==0 else [-2.235,2.235]
            for i,x in enumerate(positions):
                door = side==0 and x==0
                lit = (side+i+variant+int(z))%3!=0 or door
                window(x,z if not door else z-.195,1.12 if door else 1.02,2.09 if door else 1.22,door,side<=0 and not door,lit)
        if side%2==0:
            window(0,6.555,.93,1.02,False,side==0,True)
            for x in (-1.6,1.6):
                for i in range(3):
                    box((x,-.12,6.53-i*.118),(.25,.055,.061),rgb(0x221814))
    reset()

def balustrade(x,y,width):
    for dz,th in [(.09,.115),(.945,.124)]:
        box((x,y,3.105+dz),(width,.155,th),timber)
    slab(x,y,4.102,width+.028,.194,.083)
    count = int(width/.195)
    for i in range(count):
        u=x-width*.5+(i+.5)*(width/count)
        w=width/count*.451
        if variant:
            box((u,y,3.612),(w*1.52,.083,.792),varied(ash))
        else:
            profile=[(.141,.89),(.305,1.),(.35,.52),(.481,.52),(.519,.95),(.764,.95),(.882,.5)]
            outline=[(u+sign*r*w,3.107+h) for sign in [1,-1] for h,r in (profile if sign==1 else profile[::-1])]
            a=[(t,y-.04,h) for t,h in outline]
            b=[(t,y+.04,h) for t,h in outline]
            n=len(a)
            f=[tuple(range(n)), tuple(reversed(range(n,n*2)))]
            f.extend([(i,n+i,n+(i+1)%n,(i+1)%n) for i in range(n)])
            part.shape(a+b,f,WOOD,varied(ash),Z)
    for i in range(5 if width>5 else 2):
        u=x-width/2+i*width/(4 if width>5 else 1)
        box((u,y,3.608),(.15,.202,1.08),dark)
        box((u,y,4.153),(.209,.249,.075),ash)
        slab(u,y,4.189,.23,.27,.078)

def balcony():
    group('04  |  Laube und geschnitzte Brüstung')
    wall()
    width=8.88 if not variant else 9.96
    box((0,-.624,3.034),(width,1.36,.137),timber)
    for i in range(9):
        x=(i/8-.5)*(width-.344)
        box((x,-.705,2.868),(.16,1.522,.205),varied(ash))
        if i in (0,2,6,8):
            beam((x,-.087,2.073),(x,-1.052,2.81),.17,.145,timber)
            box((x,-.128,2.393),(.167,.18,.84),dark)
    box((0,-1.317,2.994),(width+.08,.094,.245),dark)
    box((0,-1.37,3.032),(width+.13,.038,.045),ash)
    balustrade(0,-1.17,width-.11)
    reset()
    for side in (-1,1):
        wall(side)
        u=side*(-4.19)
        v=4.8-width*.5+.055
        if side==-1 and variant:
            u=2.39
            v=0
            box((u,-.555,3.014),(4.92,1.237,.166),timber)
            for x in [.12,1.23,2.35,3.47,4.59]:
                box((x,-.69,2.855),(.13,1.38,.157),ash)
                if x<3.6 and abs(x-2.235)>.73:
                    beam((x,0,2.2),(x,-1.01,2.8),.14,.12,timber)
            balustrade(u,-1.097,4.66)
            reset()
            balustrade(-5.43,-4.75,.955)
            box((-5.38,-4.76,2.98),(1.05,.133,.206),dark)
        else:
            balustrade(u,v,1.104)
        reset()

def roof():
    group('05  |  Dachstuhl und Pfetten')
    for s in (-1,1):
        a,b = (0,-.32,8.426),(s*6.04,-.32,5.3456)
        beam(a,b,.203,9.98,rgb(0x482d21))
        for y in [-5.28,-4.41,-3.5,-2.61,-1.72,-.83,.06,.95,1.84,2.73,3.62,4.56]:
            beam((0,y,8.24),(s*6.04,y,5.162),.206,.14,varied(timber))
        for y in [-5.33,4.72]:
            beam((0,y,8.425),(s*6.11,y,5.309),.34,.14,varied(ash))
            beam((0,y+(-.08 if y<0 else .08),8.35),(s*6.11,y+(-.08 if y<0 else .08),5.231),.075,.064,timber)
        box((s*6.04,-.32,5.264),(.14,10.05,.334),timber)
        box((s*6.105,-.32,5.402),(.144,10.10,.098),iron,METAL)
    for x in [0,-2.36,2.36,-4.68,4.68]:
        z=7.975-abs(x)*.51
        box((x,-.31,z),(.247,9.99,.312),dark)
        box((x,-5.319,z),(.202,.063,.237),ash)
        beam((x,-3.642,z-1.11),(x,-4.89,z-.112),.182,.173,timber)
    for x in [-4.75,4.75]:
        box((x,0,5.818),(.23,7.4,.221),dark)

def roof_snow():
    # Die gekrümmte Deckfläche geht am Rand in einen unregelmäßigen Wulst über.
    group('06  |  Schneepolster')
    positions=[]
    fs=[]
    def point(x,y,d):
        a=sin(1.05*x+.61*y)+.55*cos(2.6*x+1.43*y)+.31*sin(4.5*y-x)
        b=.67*sin(x*5.7-y*4.4)+.44*sin(x*8.01+y*6.3)+.29*sin(15.*x+7*y)
        t=min(1.,(abs(x)/6.1)**7+(abs(y)/5.08)**6)
        z=9.088-.51*sqrt(x*x+.116)+.061*a+.014*b-d*(1.+.055*a+.115*b)
        xx=x+.056*t*(.81*sin(y*2.7)+.42*cos(y*6.1))
        yy=y+.055*t*(.77*sin(x*3.2)+.32*sin(x*7.01))
        positions.append((xx,yy-.32,z))
        return len(positions)-1

    nx,ny=68,56
    normal={}
    for j in range(ny+1):
        for i in range(nx+1):
            x=(2*i/nx-1)*5.969
            y=(2*j/ny-1)*4.904
            dx=x-min(5.582,max(-5.582,x))
            dy=y-min(4.517,max(-4.517,y))
            r=sqrt(dx*dx+dy*dy)
            if r>.387:
                x-=dx*(1.-.387/r)
                y-=dy*(1.-.387/r)
            k=point(x,y,0.)
            if r>.38:
                normal[k]=(x,y,dx/r,dy/r)
            if i and j:
                fs.append((k-nx-2,k-nx-1,k,k-1))
    edge=(list(range(nx))+[(nx+1)*j+nx for j in range(ny)]+
          [(nx+1)*ny+i for i in range(nx,0,-1)]+[(nx+1)*j for j in range(ny,0,-1)])
    last=edge
    for phi in [.28,.61,.955,1.31,1.67,1.99,2.38,2.75,3.09]:
        layer=[]
        for k in edge:
            x,y,a,b=normal[k]
            radius=.313*sin(phi)
            layer.append(point(x+radius*a,y+radius*b,.361*(1-cos(phi))))
        for i in range(len(edge)):
            fs.append((last[i-1],layer[i-1],layer[i],last[i]))
        last=layer
    part.shape(positions,fs,SNOW,snow,X,True)

def chimney():
    group('07  |  Rauchfang und Haube')
    x,y = (-1.84,.22) if not variant else (2.,-2.)
    box((x,y,8.132),(.9,.77,2.83),rgb(0xd1c3ac) if not variant else rgb(0x94513d),0)
    for z in [8.44,9.183,9.454]:
        box((x,y,z),(1.,.841,.081),stone,0)
    box((x,y,9.592),(1.095,.942,.127),iron,METAL)
    for dx in [-.405,.405]:
        for dy in [-.329,.329]:
            box((x+dx,y+dy,9.811),(.077,.077,.364),iron,METAL)
    box((x,y,10.011),(1.193,.995,.075),iron,METAL)
    slab(x,y,10.04,1.224,1.035,.166)

def details():
    group('08  |  Wintervorrat')
    wall(-1)
    box((0,-.349,-3.762),(2.92,.63,8.15),stone,0)
    box((0,-.349,.239),(2.98,.63,.156),dark)
    for row in range(7):
        for i in range(12-row//2):
            x=(i-(11-row//2)*.5)*.216
            pole((x,-.09,.408+row*.186),(x,-rng.uniform(.644,.746),.408+row*.186),rng.uniform(.093,.113),varied(dark),WOOD,7,varied(ash,.61,1.13))
    for x in [-1.381,1.381]:
        box((x,-.401,.936),(.098,.511,1.427),timber)
    box((0,-.403,1.689),(3.011,.767,.091),timber)
    slab(0,-.412,1.729,3.046,.78,.128)
    wall()
    group('09  |  Eingang und Laternen')
    for k in range(4):
        depth = 8.2-.175*k
        box((0,-.485-.32*k,.493-.175*k-depth*.5),(2.03+k*.11,.90,depth),varied(stone),0)
        box((0,-.895-.32*k,.478-.175*k),(2.08+k*.11,.14,.085),ash)
    for x in [-.947,.947]:
        box((x,-.164,2.093),(.099,.205,.44),iron,METAL)
        box((x,-.311,2.224),(.103,.391,.056),iron,METAL)
        pole((x,-.467,1.849),(x,-.467,2.164),.104,rgb(0xffcb74),LIGHT,6)
        for z,r in [(2.131,.162),(2.18,.108),(1.851,.131)]:
            pole((x,-.467,z-.033),(x,-.467,z+.033),r,iron,METAL,6)
        for i in range(4):
            box((x+.094*cos(i*pi/2),-.467+.094*sin(i*pi/2),1.974),(.019,.019,.292),iron,METAL)
    for i in [-1,1]:
        a=Vector((1.46+i*.229,-.787,.06))
        b=Vector((1.453-i*.137,-.21,2.13))
        c=b+Vector((-i*.023,-.113,.168))
        beam(a,b,.047,.096,paint,PAINT)
        beam(b,c,.051,.097,paint,PAINT)
        beam(a.lerp(b,.41),a.lerp(b,.57),.085,.102,iron,METAL)
    reset()

def exterior():
    group('10  |  Kupferrinnen und Eiszapfen')
    metal=rgb(0x57443a)
    for sign in (-1,1):
        x=sign*6.112
        pole((x,-5.27,5.187),(x,4.729,5.187),.105,metal,METAL)
        for y in [-4.94,-3.22,-1.34,.53,2.4,4.195]:
            pole((x,y,5.187),(x,y+.067,5.187),.117,iron,METAL)
        y=3.202
        bends=[(x,y,5.18),(x,y,4.91),(sign*5.038,y,4.482),(sign*5.038,y,.49),(sign*5.267,y,.259)]
        for a,b in zip(bends,bends[1:]):
            pole(a,b,.073,metal,METAL)
        for z in [.931,2.967,4.11]:
            pole((sign*5.038,y,z),(sign*5.038,y,z+.064),.087,iron,METAL)
            box((sign*4.947,y,z),(.194,.068,.051),iron,METAL)
        for center in [-4.182,-2.974,.31,2.8,4.029]:
            for j in range(rng.randint(3,8)):
                y=center+j*rng.uniform(.076,.124)
                w=rng.uniform(.017,.046)
                z=5.236
                ring=[(x+cos(i*tau/6)*w,y+sin(i*tau/6)*w,z) for i in range(6)]
                ring.append((x+rng.uniform(-.041,.041),y,z-rng.uniform(.21,.56)))
                part.shape(ring,[(i,6,(i+1)%6) for i in range(6)],GLASS,rgb(0x91c1da),Z,True)
    group('11  |  Zierwerk am Giebel')
    wall()
    # Aufgesetzte Holzrosetten zwischen Giebelfenster und Ortgang.
    for sign in (-1,1):
        x=2.736*sign
        z=6.028
        pole((x,-.093,z),(x,-.183,z),.324,dark,WOOD,16)
        pole((x,-.173,z),(x,-.203,z),.305,ash,WOOD,16)
        for i in range(8):
            phi=i*tau/8
            petals=[]
            for a,b in [(.048,0.),(.165,-.056),(.273,0.),(.165,.056)]:
                petals.append((x+a*cos(phi)-b*sin(phi),-.216,z+a*sin(phi)+b*cos(phi)))
            petals.append((x+.165*cos(phi),-.263,z+.165*sin(phi)))
            part.shape(petals,[(i,(i+1)%4,4) for i in range(4)],WOOD,timber)
        pole((x,-.205,z),(x,-.241,z),.05,dark,WOOD,8)
    reset()

def make_objects():
    for name,p in parts.items():
        mesh=bpy.data.meshes.new(name)
        mesh.from_pydata(p.v,[],p.f)
        mesh.update()
        for mat in palette:
            mesh.materials.append(mat)
        mesh.uv_layers.new(name='Holz')
        mesh.color_attributes.new(name='Farbe',type='FLOAT_COLOR',domain='CORNER')
        colors=mesh.color_attributes['Farbe']
        uv=mesh.uv_layers['Holz']
        for face,(kind,c,axis,u0,v0,smooth) in zip(mesh.polygons,p.meta):
            face.material_index=kind
            face.use_smooth=smooth
            n=face.normal
            if abs(n.dot(axis))>.99:
                axis=n.orthogonal().normalized()
            across=n.cross(axis).normalized()
            for j in face.loop_indices:
                pos=mesh.vertices[mesh.loops[j].vertex_index].co
                uv.data[j].uv=(u0+pos.dot(axis)/4.,v0+pos.dot(across)/1.4)
                colors.data[j].color_srgb=(*[min(1.,q) for q in c],1.)
        obj=bpy.data.objects.new(name,mesh)
        model.objects.link(obj)
    bpy.context.view_layer.update()

def scene_setup():
    global scene, texture, palette, model
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.preferences.filepaths.save_version=0
    scene=bpy.context.scene
    model=bpy.data.collections.new('Almhütte')
    scene.collection.children.link(model)
    texture=bpy.data.images.load(str(grainfile))
    texture.colorspace_settings.name='Non-Color'
    texture.pack()
    texture.filepath='//../../assets/huette-holz.png'
    palette=[material(name,j) for j,name in enumerate([
        'Kalkputz und Bruchstein','Lärche','Schnee','Fensterglas','Lackiertes Holz','Eisen','Licht'])]
    preview=bpy.data.collections.new('Vorschau')
    scene.collection.children.link(preview)
    camera=bpy.data.cameras.new('Objektiv')
    cam=bpy.data.objects.new('Ansicht von der Piste',camera)
    preview.objects.link(cam)
    cam.location=(-15,-22,6.8)
    cam.rotation_euler=(Vector((0,-.4,4.24))-cam.location).to_track_quat('-Z','Y').to_euler()
    camera.lens=44
    scene.camera=cam
    light=bpy.data.lights.new('Wintersonne','SUN')
    light.energy=3.84
    light.color=(1.,.865,.742)
    light.angle=.062
    sun=bpy.data.objects.new('Wintersonne',light)
    preview.objects.link(sun)
    sun.location=(-9,-8,14)
    sun.rotation_euler=Vector((.85,1.,-.91)).to_track_quat('-Z','Y').to_euler()
    scene.world=bpy.data.worlds.new("Winterhimmel")
    scene.world.use_nodes=True
    sky=scene.world.node_tree.nodes.get('Background')
    sky.inputs['Color'].default_value=(.432,.588,.855,1.)
    sky.inputs['Strength'].default_value=.53
    ground=bpy.data.meshes.new('Untergrund')
    ground.from_pydata([(-33,-45,.063),(33,-45,.063),(33,33,.063),(-33,33,.063)],[],[(0,1,2,3)])
    ground_obj=bpy.data.objects.new('Schneefeld',ground)
    preview.objects.link(ground_obj)
    scene.render.engine='CYCLES'
    scene.cycles.samples=6
    scene.cycles.max_bounces=3
    scene.cycles.use_denoising=True
    scene.render.resolution_x=1152
    scene.render.resolution_y=792
    scene.render.resolution_percentage=100
    scene.render.threads_mode='FIXED'
    scene.render.threads=6
    scene.render.filepath='//'+name+'.png'
    for area in bpy.context.screen.areas:
        if area.type == 'VIEW_3D':
            area.spaces.active.region_3d.view_perspective='CAMERA'
            area.spaces.active.overlay.show_overlays=False
            area.spaces.active.shading.color_type='VERTEX'
            area.spaces.active.shading.show_cavity=True

if __name__ == '__main__':
    from export import write
    for variant, name in enumerate(['Fichtenalm','Sonnenkogel']):
        print(name, flush=True)
        rng=random.Random(9217+variant)
        timber,dark,paint = map(rgb,(0x946043,0x563925,0x386354) if not variant else (0x895237,0x4c3021,0x9b3730))
        scene_setup()
        parts=defaultdict(Part)
        reset()
        building()
        openings()
        balcony()
        roof()
        roof_snow()
        chimney()
        details()
        exterior()
        make_objects()
        bpy.ops.wm.save_as_mainfile(filepath=str(ART/(name+'.blend')),compress=True)
        write(model,DATA/('huette-'+str(variant)+'.bin'))
        if '--no-render' not in sys.argv:
            bpy.ops.render.render(write_still=True)
