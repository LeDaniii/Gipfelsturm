"""Blender 5.3 asset build. Run from a factory-startup background session.
The editable scene is in metres, Z up. Sculpt functions work in the game's Y-up basis.
"""
import bpy, bmesh, sys, struct, time
from pathlib import Path
from math import sin, cos, atan2, sqrt, exp, pi, tau
from mathutils import Vector as V
from mathutils.bvhtree import BVHTree
import numpy as np

HERE = Path(__file__).resolve().parent
OUT = HERE.parent.parent / 'assets'
if not bpy.app.background:
    raise RuntimeError("Run as a separate background job so the current scene stays intact.")
# Separate files keep the original Alpin scene editable and untouched.
profile=sys.argv[sys.argv.index('--racer')+1] if '--racer' in sys.argv else 'alpin'
if profile not in ('alpin','lena','toni','nora'): raise ValueError(profile)
lena,toni,nora=(profile==p for p in ('lena','toni','nora'))
fitted=lena or nora
scene_name=profile.capitalize()
file_name='fahrer' if profile=='alpin' else 'fahrer_'+profile
OUT.mkdir(exist_ok=True)
bpy.ops.wm.read_factory_settings(use_empty=True)
sc = bpy.context.scene
sc.unit_settings.system = 'METRIC'
bpy.context.preferences.filepaths.save_version = 0
bpy.context.preferences.filepaths.file_preview_type = 'NONE'
X,Y,Z = V((1,0,0)), V((0,1,0)), V((0,0,1))
def vec(x,y,z): return V((x,y,z))
def to_blender(v): return v.x,-v.z,v.y
def to_game(v): return vec(v.x,v.z,-v.y)
def norm(a): return a.normalized()
def lerp(a,b,t): return a+(b-a)*t
def sat(k): return min(1,max(0,k))
def smooth(k):
    t=sat(k)
    return t*t*(3-2*t)
def gauss(x): return exp(-x*x)
def polar(t,p): return (1 if t>=0 else -1)*abs(t)**p
def interp(t,rows):
    for i in range(len(rows)-1):
        a,b=rows[i:i+2]
        if t<=b[0]: break
    c=rows[max(0,i-1)]
    d=rows[min(len(rows)-1,i+2)]
    u=sat((t-a[0])/(b[0]-a[0]))
    def hermite(j):
        m=(b[j]-c[j])*(b[0]-a[0])/(b[0]-c[0])
        n=(d[j]-a[j])*(b[0]-a[0])/(d[0]-a[0])
        return lerp(a[j],b[j],smooth(u))+u*(1-u)*((1-u)*m-u*n)
    return tuple(hermite(j) for j in range(1,len(a)))
class Basis:
    def __init__(self,p,y=Y,x=X):
        self.p=p
        self.y=norm(y)
        self.z=norm(x.cross(self.y))
        self.x=self.y.cross(self.z)
    def __call__(self,x=0,y=0,z=0): return self.p+self.x*x+self.y*y+self.z*z

# Material codes are shared with the runtime shader. The colour in the swatch
# doubles as a neutral multiplier for the dye selected in the race lobby.
palette={}
def mat(name,rgb,kind=1,gloss=.12,dye=False):
    m=bpy.data.materials.new(name)
    m['surface']=kind
    m['gloss']=gloss
    m['dye']=dye
    m['albedo']=tuple(c/255 for c in rgb)
    display=tuple((a*b/255)**2.2 for a,b in zip(rgb,(.98,.25,.095) if dye else (1,1,1)))
    m.diffuse_color=(*display,1)
    if bpy.app.version<(5,0,0):m.use_nodes=True
    shader=m.node_tree.nodes.get('Principled BSDF')
    shader.inputs['Base Color'].default_value=(*display,1)
    shader.inputs['Roughness'].default_value=.84-.71*gloss
    if kind in (4,5): shader.inputs['Metallic'].default_value=.73
    palette[name]=m
    return m
main=mat('01 Storm shell',(252,252,252),1,.19,True)
shadow=mat('02 Contrast shell',(190,192,201),1,.17,True)
ruby=mat('03 Reinforced tape',(229,231,236),2,.35,True)
midnight=mat('04 Midnight ripstop',(27,39,58),1,.16)
graphite=mat('05 Graphite stretch',(45,59,80),1,.14)
ink=mat('06 Carbon',(15,22,32),2,.19)
trim=mat('07 Rubber',(39,46,57),2,.26)
black=mat('08 Black fleece',(17,23,34))
stitch=mat('09 Overlock',(85,98,111))
ice=mat('10 Reflective ivory',(235,241,245),6,.32)
paper=mat('11 Bib nylon',(249,249,244),6,.13)
press=mat('12 Ink navy',(18,27,42),6,.13)
alloy=mat('13 Anodized metal',(156,171,180),5,.72)
helmet=mat('14 Enamel',(253,254,255),3,.58,True)
shell=mat('15 Satin carbon',(38,48,63),3,.44)
visor=mat('16 Copper mirror',(248,139,54),4,.98)
orange=mat('17 Safety orange',(253,92,24),6,.24)
grey=mat('18 Midsoles',(146,155,161),2,.19)
white=mat('19 White pigment',(240,241,235),3,.4)

def group(name):
    global collection
    collection=bpy.data.collections.new(name)
    sc.collection.children.link(collection)
def make(name,verts,faces,material,rig,sub=0,lod=.16,digit=0):
    data=bpy.data.meshes.new(name)
    data.from_pydata([to_blender(v) for v in verts],[],faces)
    data.update()
    obj=bpy.data.objects.new(name,data)
    collection.objects.link(obj)
    data.materials.append(material)
    data.polygons.foreach_set('use_smooth',np.ones(len(data.polygons),dtype=bool))
    obj['lod']=float(lod)
    obj['digit']=digit
    if digit>1: obj.hide_render=True; obj.hide_set(True)
    # Blend the fitted shell, pockets, seams and zip together. The hem stays
    # seated on the pelvis even at maximum tuck and lateral inclination.
    if fitted and rig==1 and collection.name.startswith('01 '):
        rig=skin(0,1,torso(0,.086,0),torso.y,.068)
    if callable(rig):
        a,b,w=rig(verts[0])
        g1=obj.vertex_groups.new(name=names[a]);g2=obj.vertex_groups.new(name=names[b])
        for i,p in enumerate(verts):
            w=sat(rig(p)[2])
            g1.add([i],1-w,'REPLACE')
            g2.add([i],w,'REPLACE')
    else:
        obj.vertex_groups.new(name=names[rig]).add(list(range(len(verts))),1,'REPLACE')
    if sub:
        mod=obj.modifiers.new('Tailoring • Catmull-Clark','SUBSURF')
        mod.levels=mod.render_levels=sub
    return obj

def surface(name,fun,nu,nv,material,rig,wrap=False,reverse=False,sub=0,lod=.16,digit=0):
    width=nu if wrap else nu+1
    verts=[fun(i/nu,j/nv) for j in range(nv+1) for i in range(width)]
    faces=[]
    for j in range(nv):
        for i in range(nu):
            a=j*width+i
            b=j*width+(i+1)%width
            f=(a,b,b+width,a+width)
            faces.append(f[::-1] if reverse else f)
    return make(name,verts,faces,material,rig,sub,lod,digit)

def ribbon(name,curve,w,up,material,rig,n=14,lod=0):
    def strip(u,v):
        p=curve(u)
        tangent=curve(min(1,u+.001))-curve(max(0,u-.001))
        out=up(u) if callable(up) else up
        d=norm(out.cross(tangent))
        return p+d*((v-.5)*w)
    return surface(name,strip,n,1,material,rig,lod=lod)

def cord(name,points,r,material,rig,k=6,lod=0,sub=0):
    path=list(points)
    frames=[]
    for i,p in enumerate(path):
        d=norm(path[min(i+1,len(path)-1)]-path[max(0,i-1)])
        old=frames[-1].x if frames else (Y if abs(d.dot(X))>.83 else X)
        frames.append(Basis(p,d,old))
    def fun(u,v):
        i=round(v*(len(frames)-1))
        rad=r if not callable(r) else r(v)
        return frames[i](rad*sin(tau*u),0,rad*cos(tau*u))
    return surface(name,fun,k,len(path)-1,material,rig,True,sub=sub,lod=lod)
def line(name,fn,n,r,material,rig,k=6,lod=0):
    return cord(name,(fn(i/n) for i in range(n+1)),r,material,rig,k,lod)

def loft(name,f,rows,material,rig,n=24,p=.93,sub=1,lod=.16):
    def fun(u,v):
        y,w,d,z=rows[round(v*(len(rows)-1))]
        return f(w*polar(sin(tau*u),p),y,z+d*polar(cos(tau*u),p))
    return surface(name,fun,n,len(rows)-1,material,rig,True,sub=sub,lod=lod)

def pad(name,f,w,h,d,m,rig,n=16,lod=.12):
    rows=[(h*sin(t),w*cos(t),d*cos(t),0) for t in np.linspace(-1.55,1.55,9)]
    return loft(name,f,rows,m,rig,n,.8,0,lod)

# Joint bind frames. Segments carry their length so the game can preserve cross
# sections while adapting the reach to the rope and snow.
joints=[];names=[]
def joint(name,p,y=Y,x=X,bone=False):
    f=Basis(p,y,x)
    joints.append((f,y.length if bone else 1))
    names.append(name)
    return f
hip=vec(0,.419,.107)
root=joint('Pelvis',hip)
torso=joint('Spine',hip,vec(0,cos(.23),-sin(.23)))
head=joint('Neck',torso(0,.661,-.058),vec(0,1,-.078))
arms=[];legs=[]
for s,side in [(-1,'L'),(1,'R')]:
    # The game uses these landmarks as the neutral pose for each athlete.
    if lena:
        shoulder=torso(.152*s,.438,-.016)
        elbow=vec(.248*s,.649,-.088)
        hand=vec(.102*s,.669,-.356)
    elif nora:
        shoulder=torso(.161*s,.447,-.014)
        elbow=vec(.257*s,.657,-.081)
        hand=vec(.108*s,.675,-.352)
    else:
        shoulder=torso((.207 if toni else .191)*s,.449,-.013)
        elbow=vec(.299*s,.641,-.033)
        hand=vec(.124*s,.657,-.324)
    upper=joint('Biceps.'+side,shoulder,elbow-shoulder,X,True)
    lower=joint('Forearm.'+side,elbow,hand-elbow,X,True)
    grip=joint('Grip.'+side,hand,vec(.14*s,.86,.37))
    arms.append((upper,lower,grip))
    seat=hip+X*((.110 if lena else .114 if nora else .093)*s)
    knee=vec((.198 if lena else .207 if nora else .236)*s,.568,-.247)
    ankle=vec(.317*s,.179,-.54)
    thigh=joint('Thigh.'+side,seat,knee-seat,X,True)
    calf=joint('Shin.'+side,knee,ankle-knee,X,True)
    boot=joint('Boot.'+side,ankle,vec(.025*s,1,.48),vec(1,0,.14*s))
    legs.append((thigh,calf,boot))
def skin(a,b,p,axis,r):
    return lambda v:(a,b,smooth(.5+(v-p).dot(axis)/(2*r)))


group('01  •  Three-layer jacket')
cut=[(-.008,.141,.116,.01),(.009,.17,.139,.013),(.044,.183,.142,.009),(.079,.179,.13,.008),(.111,.186,.134,.005),(.165,.173,.121,.001),(.237,.178,.129,-.001),(.32,.194,.141,-.001),(.39,.21,.145,-.005),(.449,.225,.144,-.011),(.48,.213,.137,-.012),(.51,.165,.117,-.014),(.537,.116,.092,-.018),(.551,.068,.071,-.018)]
if fitted:
    # Seated race shell. Measure the front and back depths independently so
    # the zipper can drape across the chest while the back follows the spine.
    # height, half-width, front, back. The hem sits over the pelvic pads.
    sections=[
        (-.008,.176,.125,.129),(.016,.197,.133,.151),(.050,.196,.134,.148),
        (.097,.174,.124,.130),(.147,.146,.114,.107),(.197,.131,.105,.094),
        (.235,.134,.106,.099),(.275,.148,.125,.110),(.320,.165,.155,.118),
        (.357,.172,.165,.122),(.392,.175,.150,.123),(.434,.181,.126,.119),
        (.460,.175,.119,.112),(.491,.154,.109,.106),(.522,.119,.102,.091),
        (.551,.068,.089,.053)]
    cut=[]
    for h,w,front,back in sections:
        if nora:
            w+=.007*gauss((h-.19)/.102)+.011*gauss((h-.425)/.072)+.005*gauss(h/.08)
            front+=.005*gauss((h-.287)/.113)
            back+=.006*gauss((h-.241)/.174)
        cut.append((h,w,.5*(back+front),.5*(back-front)))
def jacket(a,h,extra=0):
    x,z=sin(a),cos(a)
    w,d,b=interp(h,cut)
    if toni:w*=1.+.077*smooth(h/.16)
    # Compression folds at the waist, darts that fan towards the arm opening.
    h0=h+.009*sin(3*a+.3)*gauss((h-.04)/.09)
    cap=.28+.72*(1-max(0,z)**3)
    puck=.0032*sin(13*a+5*h)*gauss((h-.045)/.091)
    for i,(y,tilt,scale,r) in enumerate(((.048,.025,.01,.009),(.081,-.019,.008,.01),(.126,.038,.010,.014),(.173,-.032,.006,.014),(.221,.054,.007,.015),(.342,-.059,.006,.019),(.411,.043,.005,.012))):
        q=(h-y-tilt*sin(a+.7*i)-.009*sin(4*a+i))/r
        puck+=scale*(gauss(q)-.71*gauss(q+1.26))*(.74+.26*sin(2*a-i))
    puck+=.007*sin(a*15+7*h)*gauss((h-.4)/.109)*x*x
    puck+=.003*sin(24*a+37*h)*sin(7*a-12*h)
    if fitted:
        # A continuous padded front with the fabric held under tension between
        # the two curved princess seams. Leave the centre zipper almost flat.
        b-=.016*max(0,-z)**2*gauss((abs(x)-.46)/.34)*gauss((h-.352)/.068)
        puck*=.58+.21*gauss((h-.05)/.087)
    puck=cap*puck+extra
    return torso((w+puck)*polar(x,.91 if fitted else .854),h0,b+(d+puck)*polar(z,.87))
def panel_edges(t):
    if fitted:
        waist=gauss((t-.404)/.228)
        return 1.15-.27*waist+.052*t,2.14+.24*waist-.1*t
    return 1.02+.27*t+.127*sin(4*t),2.21-.21*t
def torso_pattern(u,v):
    # The side gussets, shoulder reinforcement and hem are sewn into the shell.
    h=lerp(-.008,.551,v)
    u=2*u if u<.5 else 2*(1-u)
    t=sat((h-.019)/.427)
    inner,outer=panel_edges(t)
    if u<.4:a=lerp(0,inner,u/.4)
    elif u<.7:a=lerp(inner,outer,(u-.4)/.3)
    else:a=lerp(outer,pi,(u-.7)/.3)
    return a,h
def torso_mesh(u,v):
    a,h=torso_pattern(u,v)
    return jacket(a if u<.5 else -a,h)
coat=surface('Jacket • articulated cut',torso_mesh,80,86,main,1,True,lod=.21)
for mat_slot in [shadow,midnight]:coat.data.materials.append(mat_slot)
for face in coat.data.polygons:
    row,col=divmod(face.index,80)
    i=min(col,79-col)
    if 16<=i<28 and row<69:face.material_index=1
    if row<6:face.material_index=2
# Anchor the turned-in hem to the pelvis. It keeps the lower back closed when
# the spine tilts forward and the elastic is seen from below.
def hem(u,v):
    a,_=torso_pattern(u,0)
    if u>.5:a=-a
    anchor=root(.104*sin(a),-.02,.088*cos(a))
    return lerp(anchor,torso_mesh(u,0),v)-Y*(.013*sin(pi*v))
surface('Turned hem',hem,80,4,midnight,1,True,lod=.31)
loft('Waistband',root,[(-.058,.175,.124,0),(-.019,.18,.137,.005),(.045,.171,.132,.007),(.086,.145,.11,.004)],midnight,0,28,.83,1,.19)
for s in [-1,1]:
    def panel(u,v):
        h=.019+.427*v
        inner,outer=panel_edges(v)
        a=s*lerp(inner,outer,u)
        return jacket(a,h,.0023)
    # Narrow seam covering the panel join.
    if not fitted:
        line('Side dart',lambda t:panel(0,t),32,.002,midnight,1)
    if fitted:
        # Thin piping follows both edges of the stretch insert.
        line('Back piping',lambda t:panel(0,t)+X*s*.0012,37,.0021,ice,1,6,.22)
        line('Raglan piping',lambda t:panel(1,t),37,.0023,ice,1,6,.22)
        line('Princess seam',lambda t:jacket(s*(2.55+.10*sin(pi*t)),.046+.376*t,.002),36,.0016,shadow,1,5,.24)
    def pocket(t):return jacket(s*(2.08+.54*t),.114+.177*t,.004)
    line('Pocket facing',pocket,22,.006,ink,1,6,.24)
    line('Pocket braid',lambda t:pocket(t)+torso.x*s*.003-torso.z*.0046,22,.002,stitch,1,5)
    cord('Pocket pull',[pocket(.98),pocket(.94)-torso.z*.012,pocket(.76)-torso.z*.011],.0035,alloy,1,6)
    line('Raglan shoulder seam',lambda t:jacket(s*(.55+1.88*t),.431+.066*t-.041*sin(t*pi),.002),32,.0024,shadow,1)
line('Elastic hem binding',lambda t:jacket(tau*t,.03,.002),84,.002,trim,1,6,.2)
# Inlaid reflective chest flash and matching pit zip.
for s in [-1,1]:
    def flash(x,h,d=0):
        return jacket(s*(pi-x),h,.004+d)
    surface('Chest panel',lambda u,v:flash(.137+.855*u,.389+.031*u+.014*v),27,4,shadow,1,reverse=s<0,lod=.27)
    surface('Reflective yoke',lambda u,v:flash(.137+.855*u,.397+.031*u+.005*v,.0014),27,2,ice,1,reverse=s<0,lod=.28)
    if s>0:
        line('Chest pocket',lambda t:flash(.546+.058*t,.243+.119*t,.003),21,.0045,midnight,1,6,.18)
        line('Chest pull',lambda t:flash(.604,.36-.034*t,.009),8,.0032,alloy,1,6)
    else:
        for x,y,w,h,coat_color in [(.42,.34,.188,.027,ice),(.57,.34,.18,.036,midnight)]:
            p=[flash(x-w/2,y,.004),flash(x+w/2,y,.004),flash(x+.028,y+h,.004)]
            make('Embroidery',p,[(0,1,2)],coat_color,1,lod=.7)
def zipline(t):return jacket(pi,.015+t*.52,.004)
line('Storm flap',zipline,48,.0095,midnight,1,8,.28)
line('Zip coil',lambda t:zipline(t)-torso.z*.008,48,.0026,stitch,1,5)
cord('Main zip pull',[zipline(.924)-torso.z*.01,zipline(.884)-torso.z*.015,zipline(.864)-torso.z*.014],.0045,alloy,1)
for j in range(10):
    t=.29+j*.046
    p=zipline(t)-torso.z*.01
    cord('Tooth',[p-torso.x*.003,p+torso.x*.003],.001,alloy,1,4)
# Folded hood: a curved outer fabric shell, dark lining and narrow rolled binding.
group('02  •  Hood & gaiter')
def hood(a,v):
    x,z=sin(a),cos(a)
    q=max(0,z)
    y=.488+.103*v-.071*q**3*(1-.66*v)+.009*sin(3*a+2*v)+.006*sin(7*a-v)
    roll=sin(pi*v)*(.028+.006*sin(6*a+4*v))+.005*sin(4*pi*v+3*a)
    w=.142-.028*v+roll
    d=.154+.043*q-.028*v+roll+.009*sin(5*a+3*v)
    if fitted:
        w*=.856 if lena else .89
        d*=.91
        y-=.013*(1-v)
    return torso(x*w,y,z*d-.005)
surface('Folded hood shell',lambda u,v:hood(tau*u,v),56,12,shadow,1,True,lod=.18)
def underside(u,v):
    a=tau*u
    r=hood(a,0)
    anchor=torso(.106*sin(a),.455,.102*cos(a))
    return lerp(anchor,r,v)-torso.y*(.017*sin(pi*v))
surface('Hood underside',underside,56,6,shadow,1,True,lod=.17)
surface('Ribbed inside',lambda u,v:lerp(hood(tau*u,1),torso(.081*sin(tau*u),.516,.08*cos(tau*u)),v),56,3,black,1,True,lod=.25)
line('Hood welt',lambda t:hood(tau*t,1),66,.006,main,1,8,.23)
line('Binding shadow',lambda t:hood(tau*t,.56),64,.0028,midnight,1)
for s in [-1,1]:
    line('Hood dart',lambda t:hood(s*(.42+.5*t),t),16,.0026,ruby,1)
    reach=.142 if fitted else .16
    cord('Hood drawcord',[hood(s*2.7,.64),torso(.056*s,.495,-reach),torso(.049*s,.438,-reach-.003)],.0026,ink,1,6,lod=.3)
    pad('Cord stopper',Basis(torso(.052*s,.46,-reach-.002)),.0065,.012,.006,trim,1,8,0)
loft('Neck warmer',torso,[(.468,.083,.086,-.035),(.545,.105,.094,-.032),(.611,.098,.104,-.041),(.656,.083,.089,-.046)],black,1,24,.92,1)

group('03  •  Race bib & heat transfers')
# Fabric follows the lumbar curve but spans shallow folds between the anchors.
def bib(x,y,d=0):
    if fitted:
        # A smaller stretch bib, wrapped to the fitted jacket including the
        # transfers and eyelets. Keep a little ease above the back pleats.
        h=.164+.825*(y-.131)-.006*(1-(x/.145)**2)
        x*=.735+.07*smooth((h-.17)/.228)
        width,depth,centre=interp(h,cut)
        arc=(1-min(.99,abs(x/width))**(2/.91))**(.87/2)
        return torso(x,h,centre+depth*arc+.0078+d+.001*sin(32*x+17*h))
    w=.139+.017*(y-.13)
    y=y-.012*(1-(x/w)**2)+.0023*sin(24*x+y*22)
    z=.1435+.011*sin((y-.213)*7)-1.69*x*x+.0022*sin(43*x-10*y)+.002*sin(23*y+14*x)
    # The lower edge spans the compressed fabric at the waist.
    z+=.011*gauss((y-.131)/.037)
    return torso(x,y-.012,z+d)
def patch(name,x1,x2,y1,y2,d,m,n=24,lod=.25):
    return surface(name,lambda u,v:bib(lerp(x1,x2,u),lerp(y1,y2,v),d),n,max(2,int((y2-y1)*76)),m,1,lod=lod)
patch('Binding',-.145,.145,.131,.423,.001,midnight)
patch('Race bib',-.141,.141,.135,.419,.002,paper)
patch('Mountain header',-.141,.141,.367,.419,.003,press)
patch('Safety bar',-.141,.141,.141,.152,.003,orange)
for s in [-1,1]:
    for y in [.152,.4]:
        x=s*.133
        p=bib(x,y,.004)
        pad('Eyelet',Basis(p,torso.z),.004,.0015,.004,alloy,1,8,0)
    line('Bartack',lambda u:bib(.139*s,.146+.262*u,.0034),25,.00086,stitch,1,4)
def text_mesh(label,x,y,w,h,d,m,digit=0,slant=.024):
    font=bpy.data.curves.new('Lettering','FONT')
    font.body=label
    font.font=bpy.data.fonts.load(str(OUT/'BarlowCondensed-ExtraBoldItalic.ttf'),check_existing=True)
    font.resolution_u=5
    obj=bpy.data.objects.new('Type',font)
    collection.objects.link(obj)
    bpy.context.view_layer.update()
    mesh=bpy.data.meshes.new_from_object(obj.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    bpy.data.objects.remove(obj,do_unlink=True)
    bpy.data.curves.remove(font)
    bm=bmesh.new();bm.from_mesh(mesh)
    bmesh.ops.remove_doubles(bm,verts=bm.verts[:],dist=.0001)
    bmesh.ops.triangulate(bm,faces=bm.faces[:])
    bm.verts.ensure_lookup_table()
    xs=[v.co.x for v in bm.verts];ys=[v.co.y for v in bm.verts]
    for v in bm.verts:
        dy=h*((v.co.y-min(ys))/(max(ys)-min(ys))-.5)
        v.co=vec(w*((v.co.x-min(xs))/(max(xs)-min(xs))-.5)+x+slant*dy,y+dy,0)
    for _ in range(4):
        edges=[e for e in bm.edges if e.calc_length()>.021]
        if not edges:break
        bmesh.ops.subdivide_edges(bm,edges=edges,cuts=1,use_grid_fill=True)
    bm.verts.index_update()
    points=[bib(v.co.x,v.co.y,d) for v in bm.verts]
    faces=[tuple(v.index for v in face.verts) for face in bm.faces]
    bm.free();bpy.data.meshes.remove(mesh)
    make(label,points,faces,m,1,lod=.32 if digit or label=='0' else 0,digit=digit)
text_mesh('GIPFELSTURM',.019,.393,.189,.023,.005,ice)
for x,y,w,h,m in [(-.101,.385,.034,.024,ice),(-.115,.388,.031,.031,orange)]:
    make('Summit',[bib(x-w/2,y-.008,.0055),bib(x+w/2,y-.008,.0055),bib(x+.003,y+h-.008,.0055)],[(0,1,2)],m,1,lod=1.)
text_mesh('0',-.056,.26,.099,.165,.005,press)
for i in range(1,9):
    text_mesh(str(i),.056,.26,.066 if i==1 else .098,.165,.005,press,i)


def garment(a,b,c,radii,elbow,width,s,folds,leg=False):
    # The tangent splines keep the sleeve continuous, even on the inside of a bend.
    def centre(t):
        k=width
        if t<elbow-k: return a.p+a.y*t
        if t>elbow+k: return b.p+b.y*(t-elbow)
        v=(t-elbow+k)/(2*k)
        return b.p-a.y*k*(1-v)**2+b.y*k*v*v
    def point(theta,t,extra=0):
        f=Basis(centre(t),centre(t+.0001)-centre(t-.0001))
        x,z=sin(theta),cos(theta)
        w,d=interp(t,radii)
        size=1.078 if toni else 1.
        if fitted:
            if leg:
                # The thigh follows the wider seated pelvis. Narrow knee
                # protection and a tapered shin lead into the boot gaiter.
                size=lerp(1.028 if lena else 1.055,.84 if lena else .88,smooth((t-.046)/.325))
                size=lerp(size,.964,smooth((t-elbow-.17)/.247))
            else:
                size=lerp(.749 if lena else .796,.856,smooth((t-.114)/.295))
        w*=size
        d*=size
        dr=0
        for i,(y,tilt,sz,scale,phase) in enumerate(folds):
            q=(t-y-tilt*sin(theta+phase)-.005*cos(3*theta-i+.1*s))/sz
            dr+=scale*(gauss(q)-.67*gauss(q+1.31))*(.64+.36*sin(theta*2+phase+.38*s))
        dr+=.0024*sin(8*theta+17*t)*sin(2*theta+43*t)+.0023*cos(5*theta-16*t)*sin(17*t+theta*2)
        dr=dr*smooth((t-radii[0][0])/.063)*(.72 if fitted else 1.)+extra
        return f((w+dr)*polar(x,.926),0,(d+dr)*polar(z,.926))
    return point

group('04  •  Raglan sleeves & gauntlets')
for i,s in enumerate((-1,1)):
    k=3+6*i
    upper,lower,grip=arms[i]
    el=joints[k][1]
    end=el+joints[k+1][1]-.061
    rig=skin(k,k+1,lower.p,norm(upper.y+lower.y),.131)
    armcut=[(-.083,.012,.014),(-.073,.046,.048),(-.048,.074,.073),(-.007,.089,.092),(.057,.089,.092),(.122,.084,.085),(.177,.077,.081),(el-.03,.078,.079),(el+.028,.08,.08),(el+.106,.077,.084),(end-.065,.069,.073),(end-.018,.065,.067),(end,.055,.057)]
    if fitted:
        armcut[:4]=[(-.083,.004,.005),(-.066,.038,.038),(-.039,.072,.072),(-.004,.088,.09)]
    sleeve=garment(upper,lower,grip,armcut,el,.085,s,[
        (.047,.044,.014,.006,1.3),(.11,.031,.011,.007,.2),(.17,.033,.012,.009,.12),(.219,.025,.009,.009,.01),(.251,.035,.01,.009,-.61),(.292,.023,.009,.009,.13),(.335,.026,.008,.01,-.65),(.408,.041,.013,.008,1.5),(.443,.014,.01,.008,.87),(end-.025,.019,.01,.008,.51)])
    # A single tailor's pattern places material transitions on shared mesh edges.
    # This prevents the elbow protection from cutting through the folds.
    def pattern(u,v,rise=0):
        q=u*48
        y=v*85
        r=sat((y-31)/48)
        lft,rgt=1.48-.45*r,3.83-.32*r
        if q<=18:
            a=lerp(lft,rgt,q/18)
            curve=cos(q*pi/18)
        else:
            a=lerp(rgt,lft+tau,(q-18)/30)
            curve=-cos((q-18)*pi/30)
        stripe=.022*cos(a)
        if y<=20:t=lerp(-.083,.085+stripe,y/20)
        elif y<=25:t=.085+stripe+(y-20)*.0078
        elif y<=31:t=lerp(.124+stripe,el-.073+.019*curve,(y-25)/6)
        elif y<=79:t=lerp(el-.073+.019*curve,end-.031,(y-31)/48)
        else:t=lerp(end-.031,end,(y-79)/6)
        return sleeve(s*a,t,rise)
    sleeve_mesh=surface('Pre-bent sleeve',pattern,48,85,main,rig,True,reverse=s<0,lod=.205)
    for m in [shadow,ice,midnight,ink,trim]:
        sleeve_mesh.data.materials.append(m)
    for poly in sleeve_mesh.data.polygons:
        row,col=divmod(poly.index,48)
        if 20<=row<25:poly.material_index=2 if 21<=row<23 else 1
        if row>=31 and col<18:poly.material_index=3
        if lena and row<27:poly.material_index=2 if row<20 or 23<=row<25 else 3
        if toni and row<41:poly.material_index=3 if not 19<=row<32 else 2 if 19<=row<23 or 28<=row<32 else 0
        if nora:
            if 14<=row<42:poly.material_index=3 if row<33 else 2
            if row in (21,22,25,26):poly.material_index=2
        if row>=79:poly.material_index=4 if row<83 else 5
    line('Elbow binding',lambda t:pattern(0,(31+48*t)/85,.0014),49,.002,graphite,rig)
    line('Reflector seam',lambda t:pattern(t,24/85,.0014),48,.0012,shadow,rig)
    line('Sleeve zip',lambda t:sleeve(s*1.61,.12+t*.114,.0022),26,.005,midnight,rig,6,.24)
    line('Zip tape',lambda t:sleeve(s*1.61,.12+t*.109,.006),26,.0016,alloy,rig,5)
    line('Zip tab',lambda t:sleeve(s*(1.61+t*.03),.138+t*.035,.007),8,.0035,ink,rig,6)
    line('Cuff piping',lambda t:pattern(t,.968,.0014),48,.002,stitch,rig)
    def cuff(u,v):
        inner=lower(0,end-el-.003,0)
        return lerp(pattern(u,1),inner,v*.995)
    surface('Cuff lining',cuff,48,3,ink,rig,True,reverse=s<0,lod=.29)
    surface('Sleeve facing',lambda u,v:lerp(upper(0,-.077,0),pattern(u,0),.005+.995*v),48,2,main,rig,True,reverse=s<0,lod=.27)
    l=joints[k+1][1]
    loft('Gauntlet',lower,[(l-.093,.056,.055,0),(l-.079,.062,.058,0),(l-.041,.049,.048,0),(l-.025,.053,.045,0),(l+.014,.049,.041,0)],ink,k+1,20,.85,1,.14)
    loft('Cinch',lower,[(l-.061,.056,.055,0),(l-.058,.059,.055,0),(l-.043,.054,.052,0),(l-.04,.052,.049,0)],graphite,k+1,20,.94,0,.24)
    hand=k+2
    loft('Palm',grip,[(-.052,.023,.023,.015),(-.04,.045,.036,.01),(-.011,.052,.053,.008),(.026,.05,.05,.008),(.047,.04,.034,.002),(.053,.028,.02,.006)],ink,hand,18,.84,1,.13)
    for j in range(4):
        x=s*(.033-j*.022)
        y=.004*cos(.91*j)
        path=[grip(x,-.027+y,-.01),grip(x,-.019+y,-.037),grip(x,.007+y,-.047),grip(x,.029+y,-.038),grip(x,.038+y,-.014),grip(x,.024+y,.004)]
        cord('Curled finger',path,lambda t:.0125-.002*t,trim,hand,7,.13,1)
        cord('Grip ridge',[p-grip.z*.010 for p in path[1:4]],.0022,ink,hand,5)
    cord('Thumb',[grip(-.036*s,-.026,.03),grip(-.049*s,.013,.008),grip(-.041*s,.038,-.023),grip(-.016*s,.042,-.031)],.019,graphite,hand,9,.2,1)
    line('Glove piping',lambda t:grip(.044*s,.016-.047*t,.032-.051*t),7,.003,shadow,hand)

group('05  •  Insulated trousers')
seat_cut=[(-.108,.109,.081,0),(-.106,.151,.105,.006),(-.064,.197,.133,.003),(.019,.198,.136,.004),(.087,.169,.116,0),(.116,.132,.102,0)]
if fitted:
    breadth=.213 if lena else .219
    seat_cut=[(-.108,.114,.086,0),(-.106,.156,.114,.008),(-.078,breadth-.016,.137,.013),
              (-.037,breadth,.149,.015),(.008,breadth,.146,.014),(.052,breadth-.019,.134,.011),
              (.084,.167,.105,-.004),(.106,.133,.079,-.009)]
loft('Padded seat',root,seat_cut,midnight,0,32,.91 if fitted else .87,1)
for i,s in enumerate((-1,1)):
    k=6+6*i
    thigh,calf,boot=legs[i]
    kn=joints[k][1]
    end=kn+joints[k+1][1]-.041
    rig=skin(k,k+1,calf.p,norm(thigh.y+calf.y),.128)
    cutleg=[(-.099,.028,.029),(-.082,.071,.074),(-.043,.099,.098),(.083,.11,.108),(.211,.102,.107),(.29,.094,.099),(kn-.048,.092,.097),(kn+.035,.09,.092),(kn+.15,.088,.085),(end-.121,.079,.081),(end-.055,.074,.079),(end-.023,.079,.082),(end,.073,.068)]
    pants=garment(thigh,calf,boot,cutleg,kn,.096,s,[
        (.093,.06,.021,.011,.35),(.173,.061,.018,.009,.45),(.239,.033,.017,.007,.45),(.32,.048,.014,.009,1.7),(.38,.022,.012,.008,1.1),(kn+.048,.033,.011,.009,.28),(kn+.095,.034,.012,.01,-.47),(kn+.148,.036,.013,.009,.17),(end-.112,.036,.01,.009,.01),(end-.069,.026,.011,.011,-.5),(end-.037,.022,.012,.01,.58)],leg=True)
    def trouser_pattern(u,v,offset=0):
        a=tau*u
        seam=max(.16,cos(a))
        y=v*96
        begin=kn-.133+.04*seam
        finish=kn+.152-.063*seam
        if y<=39:t=lerp(-.099,begin,y/39)
        elif y<=64:t=lerp(begin,finish,(y-39)/25)
        elif y<=88:t=lerp(finish,end-.064,(y-64)/24)
        else:t=lerp(end-.064,end,(y-88)/8)
        return pants(a,t,offset)
    trouser=surface('Trousers',trouser_pattern,48,96,graphite,rig,True,lod=.147)
    trouser.data.materials.append(midnight)
    trouser.data.materials.append(main)
    trouser.data.materials.append(ice)
    for face in trouser.data.polygons:
        row,col=divmod(face.index,48)
        if (39<=row<64 and min(col,47-col)<11) or row>=88:face.material_index=1
        if (lena or nora) and (9<=col<16 if s>0 else 32<=col<39):
            face.material_index=2 if col%3 else 3
        if toni and 66<=row<71:face.material_index=2
    for v in [39/96,64/96]:
        line('Knee binding',lambda t:trouser_pattern((t-.5)*22/48,v,.0014),22,.002,stitch,rig)
    line('Outer trouser seam',lambda t:pants(1.63*s,.017+(end-.046)*t,.003),51,.0032,midnight,rig,6,.22)
    line('Contrast tape',lambda t:pants(1.56*s,.051+.237*t,.004),22,.0024,main,rig,5,.3)
    surface('Thigh pocket',lambda u,v:pants(s*lerp(.96,1.55,u),.109+.146*v,.008+.005*sin(pi*u)*sin(pi*v)),9,11,midnight,rig,reverse=s<0,lod=.27)
    line('Pocket zipper',lambda t:pants(s*1.17,.118+.13*t,.013),14,.0037,ink,rig,6)
    # The boot overlaps the ankle opening under the gaiter.
    line('Gaiter hem',lambda t:pants(tau*t,end-.009,.003),36,.0034,trim,rig)


group('06  •  Alpine boots')
for i,s in enumerate((-1,1)):
    k=8+6*i
    f=legs[i][2]
    # Last-shaped outsole with toe spring and a recessed arch.
    def last(a,v,extra=0):
        x,z=polar(sin(a),.73),polar(cos(a),.81)
        width=.061-.011*gauss((z-.25)/.29)-.009*max(z,0)**3
        y=-.103+.042*v+.018*max(-z,0)**4+.01*gauss((z-.22)/.25)
        return f((width+extra)*x-.006*s*max(-z,0),y,-.071+(.151+extra)*z)
    sole=surface('Tread wall',lambda u,v:last(tau*u,v*1.24),36,10,ink,k,True,lod=.245)
    for m in [grey,trim]:sole.data.materials.append(m)
    for poly in sole.data.polygons:
        row=poly.index//36
        if row>=5:poly.material_index=1 if row<7 else 2
    surface('Arch',lambda u,v:lerp(f(0,-.094,-.067),last(tau*u,0),.005+.995*v),32,2,ink,k,True,lod=.28)
    # The rubber rand and midsole share vertices with the tread wall.
    for j in range(8):
        z=.055-j*.035
        w=.052-.016*gauss((z+.027)/.035)
        h=-.107+.012*gauss((z+.03)/.035)+.009*max(0,-z/.186)**4
        for t in [-1,1]:
            cord('Chevron lug',[f(t*.002,h,z),f(t*.032,h,z+.009),f(t*w,h+.001,z+.003)],.0087,trim,k,5)
    upper=[(-.071,.058,.143,-.07),(-.052,.062,.147,-.07),(-.029,.061,.14,-.066),(-.011,.058,.12,-.05),(.002,.055,.101,-.032),(.027,.056,.08,-.012),(.073,.058,.074,0),(.111,.061,.07,0)]
    loft('Laced upper',f,upper,midnight,k,28,.76,1,.12)
    def vamp(a,y,d):
        w,r,b=interp(y,upper)
        return f((w+d)*polar(sin(a),.76),y,b+(r+d)*polar(cos(a),.76))
    surface('Toe cap',lambda u,v:vamp(lerp(2.03,4.25,u),-.058+(.03+.021*sin(u*pi))*v,.003),19,5,ink,k,lod=.19)
    for t in [-1,1]:
        surface('Heel overlay',lambda u,v:vamp(t*(.36+1.49*u+.31*v),-.056+.085*v,.004),12,7,trim,k,reverse=t<0,lod=.22)
        line('Welt seam',lambda q:vamp(t*(.56+1.47*q),.026,.006),14,.002,grey,k)
        for j in range(4):
            h=-.016+.015*j
            pos=vamp(t*2.35,h,.005)
            pad('Lace hook',Basis(pos,f.y,f.x),.006,.005,.006,alloy,k,8,0)
            cord('Laces',[pos,vamp(t*2.75,h+.004,.007),vamp(pi,h+.006,.009),vamp(-t*2.75,h+.011,.007),vamp(-t*2.35,h+.015,.006)],.0032,grey if j!=2 else ruby,k,5,.25)


group('07  •  Helmet & balaclava')
# The face covering projects over the bridge of the nose and under the jaw.
facecut=[(-.149,.043,.043,-.004),(-.134,.057,.063,-.018),(-.113,.065,.09,-.02),(-.083,.072,.101,-.012),(-.059,.078,.108,-.011),(-.024,.084,.103,-.002),(.016,.09,.104,.003),(.064,.077,.085,.003),(.099,.03,.048,.01)]
def mask(a,h,d=0):
    w,r,b=interp(h,facecut)
    front=max(0,-cos(a))
    return head((w+d)*sin(a),h,b+(r+d)*cos(a)-.018*front**15*gauss((h+.055)/.026)-.005*front**5*gauss((h+.102)/.012))
surface('Shaped balaclava',lambda u,v:mask(tau*u,lerp(-.149,.099,v)),40,30,black,2,True,lod=.12)
for side in [-1,1]:
    line('Mask seam',lambda t:mask(side*(2.08+.39*t),-.041-.074*t,.0017),11,.0015,trim,2)
    for j in range(4):
        for i in range(3):
            pad('Breather',Basis(mask(side*(2.72+i*.123),-.069-.008*j,.0014),head.y,head.x),.0017,.0017,.0015,ink,2,6,0)
# Asymmetric shell, dipped rear, an extended brow and sculpted channel vents.
def cap(a,t,d=0):
    x,z=sin(a),cos(a)
    ang=t*1.553
    bottom=-.014-.04*max(0,z)**2+.04*max(0,-z)**1.5
    lift=sin(ang)**.91
    y=bottom*(1-lift)+.129*lift
    shape=cos(ang)**.89
    w=.109+.006*sin(ang*2)-.009*max(0,-z)**4
    plum=.136+.009*max(0,-z)**3+.006*max(0,-z)**6*exp(-19*t)
    bevel=.0016*sin(a*12)*sin(pi*t)**2
    lane=.004*gauss((abs(x)-.54)/.098)*sin(pi*t)**2
    return head(x*(shape*w+d+bevel-lane),y+d*lift,z*(plum*shape+d+bevel-lane)+.009*lift)
def crown(u,v):
    h=v*40
    a=min(u,1-u)*96
    k=sat((h-8)/18)
    edge_left=1.044+.86*k
    edge_right=2.214-.21*k
    if a<18:t=lerp(0,edge_left,a/18)
    elif a<30:t=lerp(edge_left,edge_right,(a-18)/12)
    else:t=lerp(edge_right,pi,(a-30)/18)
    return cap(t if u<.5 else -t,v)
dome=surface('Helmet • moulded shell',crown,96,40,helmet,2,True,lod=.185)
for m in [shell,white]:dome.data.materials.append(m)
for poly in dome.data.polygons:
    r,c=divmod(poly.index,96)
    if 18<=min(c,95-c)<30 and 8<=r<26:poly.material_index=2 if 10<=r<12 else 1
line('Rubber gasket',lambda t:cap(tau*t,.007),82,.0052,ink,2,8,.23)
surface('Interior EPS',lambda u,v:lerp(cap(tau*u,.003),head(.073*sin(tau*u),-.03,.091*cos(tau*u)),v),52,2,trim,2,True,reverse=True,lod=.25)
# Crown plug.
pad('Crown',Basis(head(0,.127,.009),head.y,head.x),.012,.002,.013,helmet,2,12,0)
for s in [-1,1]:
    for j in range(3):
        a0=s*(.295+.23*j)
        def vent(u,v):
            a=a0+(.11+.026*j)*(u-.5)*(.18+.82*sin(pi*v)**.43)
            t=.282+.232*v-.022*j+.032*sin(1.9*v)
            return cap(a,t,.0023)
        surface('Rear exhaust',vent,5,11,ink,2,lod=.27)
        line('Vent bevel',lambda t:vent(1,t),11,.0012,shadow,2)
    for index in range(2):
        def intake(u,v):
            a=pi+s*(.43+.288*index)+.13*(u-.5)*(.18+.82*sin(v*pi)**.48)
            return cap(a,.198+.309*v-.039*index,.0026)
        surface('Brow channel',intake,5,13,shell,2,lod=.2)
    # Crown graphics are integrated in the shell's material map.
    pad('Ear insert',Basis(head(.088*s,-.043,.009),head.y,head.x),.023,.053,.054,black,2,18,.17)
    pad('Ear protection',Basis(head(.101*s,-.042,.016),head.y,head.x),.013,.044,.043,trim,2,16,.21)
    cord('Chin webbing',[head(.102*s,-.025,-.03),head(.091*s,-.074,-.021),head(.066*s,-.119,-.012),head(.023*s,-.139,-.043)],.0072,ink,2,7,.28)
    cord('Rear strap',[head(.096*s,-.033,.059),head(.091*s,-.068,.032),head(.072*s,-.104,-.009)],.0058,ink,2,6,.22)
    pad('Buckle',Basis(head(.073*s,-.108,-.018),head.y,head.x),.009,.013,.012,ruby,2,8,.24)

group('08  •  Toric goggles')
def strap(a,v,d=0):
    high=.043+.0017*sin(a*3)
    y=.006-.033*cos(a*.67)+(v-.5)*high
    return head((.115+d)*sin(a),y,(.14+d)*cos(a))
def band(u,v):
    q=min(u,1-u)*72
    if q<10:a=lerp(2.27,1.58+.108*v,q/10)
    elif q<18:a=lerp(1.58+.108*v,1.16+.108*v,(q-10)/8)
    else:a=lerp(1.16+.108*v,0,(q-18)/18)
    return strap(a if u>.5 else -a,v)
fabric=surface('Elastic band',band,72,12,ink,2,lod=.24)
fabric.data.materials.append(stitch)
fabric.data.materials.append(white)
for poly in fabric.data.polygons:
    r,c=divmod(poly.index,72)
    if r in [1,10]:poly.material_index=1
    if 10<=min(c,71-c)<18 and 2<=r<10:poly.material_index=2
for s in [-1,1]:
    for i in range(2):
        surface('Adjuster',lambda u,v:strap(s*(.55+.079*u+.17*i),-.047+v*1.094,.005),5,4,trim,2,reverse=s<0,lod=.3)
surface('Band keeper',lambda u,v:strap((u-.5)*.167,-.31+1.83*v,.005),9,7,shell,2,lod=.34)
pad('Keeper stud',Basis(head(0,-.048,.147),head.z,head.x),.005,.002,.005,alloy,2,9,.27)
def lens(u,v,border=0,d=0):
    # Toric lens with a raised nose cutout, rounded corners and temple wrap.
    t=(u*2-1)
    b=v*2-1
    a=t*(1.239+border*.047)*(1-.105*abs(b)**5)
    x=(.114+d)*sin(a)
    top=.028-.012*t*t+.004*border
    bottom=-.058+.029*gauss(t/.174)+.012*t*t-.004*border
    y=lerp(bottom,top,v)
    z=-(.151+d)*cos(a)-.009+.009*b*b
    return head(x,y,z)
# Glass and gasket share a boundary. The bevel turns in towards the foam, and
# no hidden second lens can interfere with depth tests far down the course.
def optical(u,v):
    x=u*60
    y=v*26
    a=sat((x-3)/54)
    b=sat((y-3)/20)
    edge=max(abs(x-30)-27,abs(y-13)-10,0)
    if edge==0:return lens(a,b,0,.001)
    return lens(a,b,edge*.83,.001-.0017*edge**1.87)
glass=surface('Double lens',optical,60,26,visor,2,reverse=True,lod=.285)
glass.data.materials.append(trim)
glass.data.materials.append(ink)
for poly in glass.data.polygons:
    row,col=divmod(poly.index,60)
    margin=min(row,col,59-col,25-row)
    if margin<3:poly.material_index=1 if margin==2 else 2
for v in [0,1]:
    line('Lens rim',lambda u:lens(u,v,.64,-.002),44,.0026,ink,2,7,.16)
for s in [0,1]:
    line('Temple pad',lambda v:lens(s,v,.89,-.004),19,.005,ink,2,8,.21)
    pad('Latch',Basis(lens(s,.51,.63,-.001),head.y,head.x),.007,.014,.017,shell,2,10,.21)


# Hair is bound to the helmet at the root and to the jacket lower down.
# This keeps it clear of the race bib while braking and in the tuck.
if lena or nora:
    group('09  •  Hair and bindings')
    hair=[mat('Hair %d'%i,c,10,.28) for i,c in enumerate(
        [(79,37,21),(142,60,30),(175,76,33),(199,97,46),(227,143,69)] if nora else
        [(92,57,24),(148,93,42),(190,134,66),(222,174,94),(244,208,129)])]
    def curve(points,t):
        u=t*(len(points)-1)
        i=min(int(u),len(points)-2)
        a,b=points[i:i+2]
        return lerp(a,b,smooth(u-i))+((b-points[max(0,i-1)])*(1-u+i)-(points[min(i+2,len(points)-1)]-a)*(u-i))*(u-i)*(1-u+i)*.5
    def attachment(v):
        return 2,1,smooth((head.p.y-v.y-.045)/.108)
    for s in (-1,1):
        for j in range(5):
            def wisp(t):
                return head(s*(.087+.007*sin(pi*t)+.0028*j),-.03-t*(.116+j*.007),-.016-.047*t+.004*j+.012*sin(t*4+j*.48))
            line('Temple locks',wisp,13,lambda t:.005*(1.-t*.94),hair[j],2,5,.25)
    if lena:
        for s in (-1,1):
            points=[head(s*.079,-.027,.023),head(s*.109,-.066,.004),
                    torso(s*.131,.556,-.067),torso(s*.127,.503,-.129),
                    torso(s*.105,.445,-.151),torso(s*.102,.368,-.177),
                    torso(s*.094,.303,-.153),torso(s*.091,.22,-.112)]
            for j in range(3):
                def braid(t):
                    a=tau*(5.2*t+j/3)
                    taper=1.-.56*t*t
                    return curve(points,t)+(X*(s*.014*sin(a))+Z*(.0075*cos(2*a)))*taper
                line('Braided plait',braid,86,lambda t:.0128*(1.-.53*t*t),hair[1+j],attachment,7,.35)
                for k in (-1,1):
                    line('Silk strand',lambda t:braid(t)+X*(k*.0035)-Z*.0093*(1.-.5*t*t),80,.0018,hair[4 if j==2 else 2],attachment,4,0)
            end=points[-1]
            for k in range(3):
                pad('Knit tie',Basis(end+Y*(.006*k),Y,X),.018,.006,.014,main if k!=1 else ice,1,10,.4)
            for k in range(7):
                line('Plait ends',lambda t:end-Y*(t*(.053+.008*sin(k)))+X*((k-3)*(.0026+.004*t)-s*.008*t*t)+Z*(.005*cos(k)+.012*t*t),10,
                    lambda t:.0055*(1.-.92*t**3),hair[k%4+1],1,5,.25)
    if nora:
        points=[head(0,-.041,.103),head(.017,-.064,.171),
                torso(.064,.607,.215),torso(.118,.563,.236),torso(.159,.492,.220),
                torso(.161,.417,.163),torso(.163,.326,.127),torso(.128,.257,.117)]
        def tie(v):return 2,1,smooth((v.z-.054)/.125)
        for j in range(19):
            a=j*2.39996
            r=.026*sqrt(j/19)
            def lock(t):
                phi=a+t*2.43+.16*sin(14*t)
                size=(.32+.86*smooth(t*3))*(1.-.48*t*t)
                return curve(points,t*(.911+.074*cos(j*4)))+vec(r*cos(phi)*size,.011*sin(t*6+a),r*sin(phi)*size)
            line('Copper ponytail',lock,36,lambda t:(.0119-.0036*t)*(1.-.97*t**7),hair[1+(j*7)%3],tie,7,.22)
            if j>7:
                line('Fine locks',lambda t:lock(t)+vec(.005,0,.005),29,.0017,hair[4 if j%3 else 0],tie,4,0)
        for j in range(3):
            pad('Ponytail elastic',Basis(head(.012,-.064,.154+j*.008),head.z,head.x),.032,.008,.031,ice if j==1 else main,2,12,.29)
if toni:
    group('09  •  Beard and moustache')
    beard=[mat('Beard %d'%i,c,1,.14) for i,c in enumerate([(57,30,19),(80,40,22),(100,54,30),(125,70,37)])]
    skin_tone=mat('Exposed skin',(198,127,87),1,.11)
    pad('Nose',Basis(head(0,-.048,-.131),head.y,head.x),.023,.022,.021,skin_tone,2,16,.22)
    for s in [-1,1]:
        pad('Cheek',Basis(head(.037*s,-.056,-.108),head.y,head.x),.031,.02,.018,skin_tone,2,12,.3)
        for k in range(6):
            def stache(t):
                return head(s*(.001+.063*t),-.067+.002*k-.023*t*t-.003*cos(t*5),-.152+.055*t*t+.001*k)
            line('Moustache',stache,15,.0052,beard[k%4],2,6,.35)
    for j in range(47):
        a=(j-23)/23.
        def whisker(t):
            return head(.083*a*(1.-.61*t*t),-.072+.024*a*a-(.097+.009*sin(j*13)-.035*a*a)*t,
                        -.138+.102*abs(a)**2.4+.035*t*t-.007*sin(t*3)+.0018*sin(14*t+j))
        line('Beard',whisker,14,lambda t:.009*(1.-.96*t**4),beard[(j*7)%4],2,6,.23)
# Racer-specific textile designs and helmet paint masks.
if profile!='alpin':
    coat.data.materials.append(ice)
    for f in coat.data.polygons:
        row,col=divmod(f.index,80)
        a=min(col,79-col)
        if lena:
            if row>=64:f.material_index=3
            if row in (60,61):f.material_index=2
        if nora:
            band=row
            if 49<=band<54 or 56<=band<58:f.material_index=3
            elif 58<=band<68:f.material_index=2
        if fitted and 16<=a<28 and 6<=row<59:
            f.material_index=2
        if toni:
            if row<34 or row>70:f.material_index=2
            if 34<=row<37 or 67<=row<70:f.material_index=3
    for poly in dome.data.polygons:
        r,c=divmod(poly.index,96)
        d=min(c,95-c)
        if lena and (r>25 or d<3 or d>44):poly.material_index=2
        if nora and 16<=r<19 and 16<=d<=32:poly.material_index=2
        if toni and (r>27 or r<9):poly.material_index=1
        if toni and 23<r<27:poly.material_index=2

def export(detail):
    print('Evaluating high' if detail else 'Evaluating low',flush=True)
    objects=[o for o in sc.objects if o.type=='MESH' and (detail or o['lod']>0)]
    for obj in objects:
        obj.hide_set(False)
        if not detail and len(obj.data.polygons)>3:
            mod=obj.modifiers.new('Distance','DECIMATE')
            mod.ratio=min(1.,obj['lod']*.82)
            mod.use_collapse_triangulate=True
    graph=bpy.context.evaluated_depsgraph_get()
    graph.update()
    pos=[];normal=[];faces=[];skin_data=[];counts={}
    partitions=[]
    # Shared outfit first. Alternative numbers follow as individually indexed patches.
    for digit in range(9):
        first=len(pos);first_index=len(faces)
        for obj in objects:
            if obj['digit']!=digit:continue
            ev=obj.evaluated_get(graph)
            mesh=ev.data
            mesh.calc_loop_triangles()
            counts.setdefault(obj.users_collection[0].name,0)
            counts[obj.users_collection[0].name]+=len(mesh.loop_triangles)
            mapping=[names.index(g.name) for g in obj.vertex_groups]
            # Split material boundaries only after smoothing and decimating.
            remap={}
            mats=[(tuple(m['albedo']),(int(m['gloss']*255),int(m['dye']),m['surface'])) for m in obj.data.materials]
            for tri in mesh.loop_triangles:
                material=tri.material_index
                rgb,meta=mats[material]
                corners=[]
                for vid in tri.vertices:
                    key=(vid,material)
                    if key not in remap:
                        remap[key]=len(pos)
                        vert=mesh.vertices[vid]
                        p=to_game(vert.co)
                        n=to_game(vert.normal)
                        pos.append(p)
                        normal.append(norm(n) if n.length>.001 else Y)
                        g=vert.groups
                        a=mapping[g[0].group] if len(g) else mapping[0]
                        b=mapping[g[1].group] if len(g)>1 else a
                        weight=round(255*sat(g[1].weight)) if len(g)>1 else 0
                        skin_data.append((a,b,weight,rgb,meta))
                    corners.append(remap[key])
                faces.append(tuple(corners))
        partitions.append((first,len(pos)-first,first_index*3,(len(faces)-first_index)*3))
    print('Stats:',len(pos),len(faces),counts,partitions,flush=True)
    if '--stats' in sys.argv:return
    tree=BVHTree.FromPolygons(pos,faces[:partitions[0][3]//3],all_triangles=True)
    samples=18 if detail else 10
    rays=[(sqrt((i+.5)/samples)*cos(i*2.39996),sqrt((i+.5)/samples)*sin(i*2.39996),sqrt(1-(i+.5)/samples)) for i in range(samples)]
    def visibility(p,n):
        tangent=norm(n.cross(X if abs(n.x)<.8 else Y))
        other=n.cross(tangent)
        total=0
        start=p+n*.0045
        for x,y,z in rays:
            hit=tree.ray_cast(start,tangent*x+other*y+n*z,.103)[3]
            if hit is not None:total+=(1-hit/.103)**1.4
        return 1.-.49*total/samples
    path=OUT/(file_name+('.bin' if detail else '_fern.bin'))
    temp=path.with_suffix('.tmp')
    with temp.open('wb') as out:
        out.write(struct.pack('<4s2I',b'GFR2',len(pos),len(faces)*3))
        for f,l in joints:out.write(struct.pack('<13f',*f.p,*f.x,*f.y,*f.z,l))
        for partition in partitions:out.write(struct.pack('<4I',*partition))
        for p,n,(a,b,weight,rgb,meta) in zip(pos,normal,skin_data):
            ao=visibility(p,n)
            out.write(struct.pack('<6h9B',*(round(x*20000) for x in p),*(round(x*32767) for x in n),a,b,weight,*(round(255*c*ao) for c in rgb),*meta))
        out.write(np.array(faces,dtype='<u4').tobytes())
    temp.replace(path)
    print(path,path.stat().st_size,flush=True)

def studio():
    group('09  •  Studio')
    def point(obj,at):
        obj.rotation_euler=(V(to_blender(at))-obj.location).to_track_quat('-Z','Y').to_euler()
    target=vec(0,.63,-.122)
    for name,p in [('Rear',vec(.92,1.35,2.38)),('Finish',vec(-1.78,1.38,-2.61)),('Profile',vec(3,.8,-.25))]:
        camera=bpy.data.objects.new(name,bpy.data.cameras.new(name))
        collection.objects.link(camera)
        camera.location=to_blender(p)
        camera.data.type='ORTHO'
        camera.data.ortho_scale=1.38
        point(camera,target)
    for p,power,size,color in [(vec(-1.2,2,.8),118,1.65,(1.,.89,.8)),(vec(1.7,1.3,-1.1),103,1.43,(.68,.78,1.)),(vec(-.8,1.8,-1.8),96,1.87,(1.,1.,1.))]:
        light=bpy.data.lights.new('Softbox','AREA')
        light.energy=power; light.shape='DISK';light.size=size;light.color=color
        obj=bpy.data.objects.new('Softbox',light);collection.objects.link(obj)
        obj.location=to_blender(p)
        point(obj,target)
    sc.world=bpy.data.worlds.new('Studio sky')
    sc.world.color=(.22,.28,.35)
    sc.camera=bpy.data.objects['Rear']
    sc.render.engine='CYCLES'
    sc.cycles.samples=6
    sc.cycles.max_bounces=2
    sc.cycles.use_denoising=True
    sc.render.resolution_x=sc.render.resolution_y=720
    sc.render.resolution_percentage=100
    sc.render.image_settings.file_format='PNG'
    for area in bpy.context.screen.areas:
        if area.type=='VIEW_3D':
            area.spaces.active.region_3d.view_distance=2
            area.spaces.active.region_3d.view_location=to_blender(target)
            area.spaces.active.shading.color_type='MATERIAL'
            area.spaces.active.overlay.show_overlays=False

studio()
if '--from-scene' in sys.argv:
    bpy.ops.wm.open_mainfile(filepath=str(HERE/(scene_name+'.blend')))
    sc=bpy.context.scene
elif '--stats' not in sys.argv:
    bpy.ops.wm.save_as_mainfile(filepath=str(HERE/(scene_name+'.blend')),compress=True)
if '--preview' in sys.argv:
    for name in ['Rear','Finish','Profile']:
        sc.camera=bpy.data.objects[name]
        sc.render.filepath=str(HERE/((profile+'-' if profile!='alpin' else '')+name+'.png'))
        bpy.ops.render.render(write_still=True)
export(True)
export(False)
