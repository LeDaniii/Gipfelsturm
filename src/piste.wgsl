// Der überdeckte Pixelanteil eines periodischen Fadens. Das Integral über
// das Pixelfenster geht in der Ferne in die mittlere Maschendichte über.
fn thread_area(q:vec2f,thickness:vec2f)->vec2f{
    return floor(q)*thickness+min(fract(q),thickness);
}
fn catch_net(i:Pixel)->vec4f {
    let v=scene.eye.xyz-i.p;
    let dist=length(v);
    let angle=abs(dot(i.n,normalize(v)));
    let q=i.uv+vec2f(0.13*sin(0.37*i.uv.x)+0.29*i.uv.y,0.12*sin(0.34*i.uv.x));
    let stride=max(vec2f(0.002),fwidth(q));
    let width=vec2f(0.065+0.043*(1.-angle),0.065);
    let a=q+0.5*width;
    let thread=saturate((thread_area(a+0.5*stride,width)-thread_area(a-0.5*stride,width))/stride);
    let cover=thread.x+thread.y-thread.x*thread.y;
    let wrap=0.82+0.18*abs(dot(scene.sun.xyz,i.n));
    let light=wrap*sun_patch(i.p)*visibility(i.p,vec3f(0.,1.,0.));
    let nylon=0.945+0.055*cos(7.*(q.x+q.y))*(1.-smoothstep(0.15,0.89,length(stride)));
    let base=i.col.rgb*nylon*mix(vec3f(0.58,0.705,0.773),vec3f(1.11,1.15,1.07),light);
    let knot=0.17*thread.x*thread.y;
    let fade=1.-smoothstep(174.,267.,dist);
    let night=scene.daylight.y;
    let fog=exp(-0.013*scene.weather.z*dist);
    return vec4f((base*(1.-knot)+0.038)*mix(1.,0.63,night),saturate(cover*1.14)*fade*fog);
}

// Gefrorener Sprühnebel, den die Kante über den Schnee hebt.
// Das feine Material streut im Gegenlicht stärker als die gröberen Kristalle.
fn edge_mist(i:Pixel,q:vec2f)->vec4f{
    let seed=i.n.z;
    let whirl=noise(q*3.47+seed);
    let powder=noise(q*8.33+whirl+seed);
    let fringe=noise(q*23.1+vec2f(seed,whirl));
    let density=max(0.,0.88-dot(q,q)+0.27*(whirl-0.5)+0.16*(powder-0.5));
    let light=visibility(i.p,vec3f(0.,1.,0.))*sun_patch(i.p);
    let against=pow(saturate(dot(scene.sun.xyz,normalize(i.p-scene.eye.xyz))),6.);
    let tint=mix(vec3f(0.571,0.692,0.841),vec3f(1.29,1.22,1.108)+against*0.68,light);
    let opacity=density*density*(0.39+0.65*whirl+0.48*powder+0.43*fringe);
    return vec4f(i.col.rgb*tint*mix(1.,0.71,scene.daylight.y),saturate(opacity*i.col.a));
}

// Doppelspur eines Schipaars. Der glatte Einschnitt ist von einem
// seitlich aufgeworfenen, hellen Schneewall eingefasst.
fn edge_marks(p:vec2f,grain:vec2f)->vec3f {
    var cut=vec3f(0.);
    for(var k=0;k<5;k++) {
        let j=f32(k);
        let seed=j*14.64;
        let bend=p.y*(0.063+0.0083*j)+seed;
        let wave=sin(bend)*1.17+0.79*sin(bend*0.57+seed);
        let path=p.x+wave+1.09*(j-2.);
        let y=abs(path)-(0.21+0.06*cos(0.041*p.y+seed));
        let aa=max(0.003,fwidth(y));
        let width=(0.036+0.023*abs(cos(bend)))*(0.97+0.12*grain.x);
        let groove=1.-smoothstep(width*0.16,width+aa,abs(y));
        let crest=1.-smoothstep(0.002,0.061+aa,abs(y-0.049));
        let strength=width/(width+aa)*(0.64+0.35*cos(0.33*bend+seed));
        cut+=vec3f(groove,crest,sign(path)*clamp(y/width,-1.,1.)*groove)*strength;
    }
    return clamp(cut,vec3f(0.,0.,-1.),vec3f(1.));
}

// Maßgleich zu race/surface.rs. Berechnet im unverzerrten Koordinatensystem
// der Strecke, auf der im Schneenetz gespeicherten Linie des gewählten Laufs.
// Die Steigungen der Wellen und Rillen sind analytisch. Eine zusätzliche
// Textur oder ein dichteres Schneenetz ist dafür nicht nötig.
struct SnowWear {
    polish: f32,
    bank: f32,
    groove: f32,
    wave: f32,
    gradient: vec2f,
}
fn race_wear(uv:vec2f, axis:f32, dist:f32, pixel:f32)->SnowWear {
    var wear:SnowWear;
    if scene.daylight.w<0. || dist>=95. || abs(axis)>5.5 {
        return wear;
    }
    let sl=scene.daylight.w>0.5;
    let s=uv.y;
    let start=select(25.,15.,sl);
    let finish=select(-scene.piste.w,scene.jumps.x,sl);
    let worn=smoothstep(start,start+5.,s)*(1.-smoothstep(finish-8.,finish,s))
             *(1.-smoothstep(48.,95.,dist));
    let seed=scene.sun.w*1.73;
    let scale=select(1.,0.63,sl);
    let phase=s*select(0.145,0.34,sl)+seed;
    let turn=sin(phase);
    let pressure=sin(phase*1.82+seed);
    let weight=sin(phase*0.47-seed);
    let channel=axis-scale*(0.28*turn+0.14*pressure);
    let wall=abs(channel)-0.244-0.04*weight;
    let radius=select(0.173,0.127,sl);
    let u=wall/radius;
    let cut=worn*(0.71+0.18*weight+0.11*pressure*sign(channel))
            *(1.-smoothstep(0.4*radius,1.6*radius,pixel));
    let trench=max(0.,1.-u*u);
    wear.groove=cut*trench*trench;
    let side=axis/scale-0.21*turn;
    let lane=abs(side);
    let rim=1.66+0.25*pressure+0.19*weight;
    let v=(lane-rim)/0.66;
    let rise=max(0.,1.-v*v);
    let loose=worn*(0.69+0.31*turn*sign(axis));
    wear.bank=loose*rise*rise;
    wear.polish=worn*(0.64+0.24*pressure+0.12*weight)
            *(1.-smoothstep(0.25,rim-0.12,lane));
    let slope=cut*2.598*sign(channel)*u*trench;
    wear.gradient.x=0.25*slope-0.22*loose*sign(side)*v*rise;

    let interval=select(96.,46.,sl);
    let cell=floor(s/interval);
    let offset=select(vec2f(0.59,0.145),vec2f(0.71,0.102),cell==0.);
    let center=interval*(cell+offset.x+offset.y*sin(2.26*cell+seed));
    let d=s-center+0.19*uv.x+0.23*sin(0.71*uv.x+seed);
    if abs(d)<7.5 {
        let strength=sin(1.77*cell-seed+0.8);
        let height=worn*(0.76+0.24*strength)*(1.-smoothstep(0.85,5.2,lane));
        let span=select(4.7+0.78*strength,2.32+0.29*strength,sl);
        let q=4.*(d/span-vec4f(0.,0.38,0.78,1.1));
        let arc=max(vec4f(0.),1.-q*q);
        let peaks=height*vec4f(1.,-0.77,0.48,-0.32);
        wear.wave=dot(arc*arc,peaks);
        let slopeAlong=dot(-4.*q*arc,peaks)*select(0.111,0.17,sl);
        wear.gradient+=slopeAlong*vec2f(0.19+0.163*cos(0.71*uv.x+seed),1.);
    }
    return wear;
}
