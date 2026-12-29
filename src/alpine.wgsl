struct Scene {
    vp: mat4x4f,
    inv: mat4x4f,
    light: mat4x4f,
    close_light: mat4x4f,
    eye: vec4f,
    sun: vec4f,
    lens: vec4f,
    shutter: vec4f,
    sleds: array<vec4f, 8>,
    lamps: array<vec4f,12>,
    weather: vec4f, // Eis, lockerer Schnee, Nebel, Schneefall
    daylight: vec4f, // Sonne, Flutlicht, gewähltes Wetter, Rodel -1 / Abfahrt 0 / Slalom 1
    cloud_layer: vec4f, // Versatz in Weltmetern, Höhe, geschlossene Bewölkung
    fisheye: vec4f,
    slalom_guide: vec4f, // Rennmeter, untere Stange, Mitte x, halbe Breite oder negative Länge
    piste: vec4f, // Querposition, Rennmeter, halbe Breite, Slalomlauf 0/1 oder negative Abfahrtslänge
    jumps: vec4f, // vier markierte Absprungkanten oder im Slalom die Länge in x
    wind: vec4f,
};
@group(0) @binding(0) var<uniform> scene: Scene;
@group(0) @binding(1) var linear_s: sampler;
@group(0) @binding(2) var forest: texture_2d<f32>;
@group(0) @binding(3) var panorama: texture_2d<f32>;
@group(0) @binding(4) var snow: texture_2d<f32>;
@group(0) @binding(5) var banners: texture_2d<f32>;
@group(0) @binding(6) var cliff: texture_2d<f32>;
@group(0) @binding(7) var cliff_n: texture_2d<f32>;
@group(0) @binding(8) var clouds: texture_2d<f32>;
@group(0) @binding(9) var branches: texture_2d<f32>;
@group(0) @binding(10) var wood: texture_2d<f32>;
@group(0) @binding(11) var corduroy: texture_2d<f32>;
@group(0) @binding(12) var terrain_light: texture_2d<f32>;
@group(1) @binding(0) var shadows: texture_depth_2d;
@group(1) @binding(1) var close_shadows: texture_depth_2d;
@group(1) @binding(2) var pcf: sampler_comparison;

struct Vtx {
    @location(0) pos: vec3f,
    @location(1) n: vec3f,
    @location(2) col: vec4f,
    @location(3) uv: vec2f,
    @location(4) kind: f32,
}
struct Pixel {
    @builtin(position) clip: vec4f,
    @location(0) p: vec3f,
    @location(1) n: vec3f,
    @location(2) col: vec4f,
    @location(3) uv: vec2f,
    @location(4) @interpolate(flat) kind: u32,
    @location(5) bend: f32,
    @location(6) deposit: vec2f, // Höhe mit Vorzeichen, Abstand von der Rennlinie
    @location(7) @interpolate(flat) lod: u32, // 0 voll, 1..255 Nahanteil, +256 Gegenmaske
}
struct Fabric {
    p: vec3f,
    n: vec3f,
}
fn flag(v:Vtx) -> Fabric {
    let axis=scene.wind.xyz;
    let across=vec3f(-axis.z,0.,axis.x);
    let time=scene.eye.w;
    let u=v.uv.x;
    let y=v.uv.y;
    let width=v.col.x;
    // Weite Böen spannen den Stoff, kleine Wellen laufen bis zum Saum.
    let gust=sin(1.43*time-dot(v.pos.xz,vec2f(0.065,0.023)));
    let tension=saturate(0.53+0.29*gust+0.23*scene.weather.w-0.18*scene.weather.z);
    let phase=dot(v.pos.xz,vec2f(0.38,0.21));
    let wave=8.3*u-5.8*time+phase+1.23*y;
    let flutter=15.7*u-9.3*time+1.9*phase-2.7*y;
    let amp=(0.073-0.026*tension)*(0.86+0.28*y);
    let lateral=amp*sin(wave)+0.014*u*sin(flutter);
    let span=0.862+0.083*tension;
    let fall=(0.29-0.23*tension)*(0.45+0.55*u)-0.036*sin(wave-1.1);
    let p=v.pos+width*u*(axis*span+across*lateral-vec3f(0.,fall,0.));
    // Tangente der beiden Wellen. Die Normale wandert mit der Falte mit.
    let slope=lateral+u*(8.3*amp*cos(wave)+0.014*(sin(flutter)+15.7*u*cos(flutter)));
    let twist=width/v.col.y*u*(1.23*amp*cos(wave)-0.0378*u*cos(flutter));
    return Fabric(p,normalize(across*span-axis*slope+vec3f(0.,twist,0.)));
}
fn world(v: Vtx, light:bool) -> vec3f {
    if v.kind>=32. && v.kind<=34. {
        // Je ein 64-m-Feld pro Kabinenabstand. Gleiche Phase auf allen
        // Feldern eines Strangs, dadurch nahtloser Lauf über die Stützen.
        let dir=vec2f(cos(v.uv.y),-sin(v.uv.y));
        let t=fract(0.066*scene.eye.w+dot(dir,vec2f(0.23,0.11))+0.12);
        let y=v.uv.x*t-7.6*t*(1.-t);
        return v.pos+vec3f(dir.x*64.*t,y,dir.y*64.*t);
    }
    if v.kind==35. {
        let ray=normalize(scene.eye.xyz-v.pos);
        let across=normalize(vec3f(ray.z,0.,-ray.x));
        let vertical=cross(ray,across);
        let offset=(v.uv-0.5)*v.n.xy*2.;
        return v.pos+across*offset.x-vertical*offset.y;
    }
    if v.kind==38. {
        let t=scene.eye.w*(3.46+0.009*v.uv.y)+v.uv.y;
        return v.pos+v.uv.x*v.uv.x*vec3f(0.085*cos(t),0.05*sin(t*2.),0.138*sin(t));
    }
    if v.kind==37. {return flag(v).p;}
    if v.kind==4. {
        // Das Tor ist an beiden Stangen fixiert. Nur der quer zum Tuch
        // gerichtete Windanteil baucht die Mitte des Panels aus.
        let u=v.uv.x;
        let pressure=dot(v.n,scene.wind.xyz);
        let ripple=sin(v.pos.x*5.2+v.pos.z*0.22-scene.eye.w*5.8);
        return v.pos+v.n*(4.*u*(1.-u)*pressure*(0.059+0.023*ripple));
    }
    if v.kind==2. || v.kind==49. {
        var toEye=scene.eye.xyz-v.pos;
        if light {toEye=scene.sun.xyz;}
        let across=normalize(vec3f(toEye.z,0.,-toEye.x));
        return v.pos+across*(fract(v.uv.x*4.)-0.5)*v.n.x+vec3f(0.,(1.-v.uv.y)*v.n.y,0.);
    }
    return v.pos;
}
@vertex fn vertex(v:Vtx,@builtin(instance_index) lod:u32)->Pixel{
    if v.kind==37. {
        let cloth=flag(v);
        return Pixel(scene.vp*vec4f(cloth.p-scene.eye.xyz,1.),cloth.p,cloth.n,v.col,v.uv,37u,0.,vec2f(0.),lod);
    }
    let p=world(v,false);
    var col=v.col;
    var bend=0.;
    var deposit=vec2f(0.);
    if v.kind==1. {
        // snow_profile: Eis, Kantendruck im ersten und im zweiten Lauf.
        let profile=u32(v.col.g);
        let shift=select(8u,16u,scene.piste.w>0.5);
        bend=(f32((profile>>shift)&255u)-127.)/127.;
        col.g=f32(profile&255u)/255.;
        if scene.lens.w>1.5 {
            // Der grobe Lichtverlauf ändert sich langsamer als das Schneeraster.
            // Die Nahschatten bleiben im Fragmentprogramm scharf.
            let sky=terrain_at(v.uv,col.w);
            deposit=vec2f(sky.x*sun_patch(p),sky.y);
        } else if scene.daylight.w==0. {
            let code=f32(profile>>16u)-127.;
            deposit=vec2f(sign(code)*f32(u32(abs(code))&15u)/15.,
                          1.32+0.20*floor(abs(code)/16.));
        }
    }
    return Pixel(scene.vp*vec4f(p-scene.eye.xyz,1.),p,v.n,col,v.uv,u32(v.kind),bend,deposit,lod);
}
struct ShadowPixel{
    @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
    @location(1) @interpolate(flat) kind: u32,
}
@vertex fn shadow_v(v:Vtx)->ShadowPixel{
    return ShadowPixel(scene.light*vec4f(world(v,true),1.),v.uv,u32(v.kind));
}
@vertex fn close_v(v:Vtx)->ShadowPixel{
    return ShadowPixel(scene.close_light*vec4f(world(v,true),1.),v.uv,u32(v.kind));
}
@fragment fn shadow_f(i:ShadowPixel){
    if (i.kind==2u || i.kind==49u) && textureSampleLevel(forest,linear_s,i.uv,2.).a<0.33 {discard;}
    if i.kind==12u && textureSampleLevel(branches,linear_s,i.uv,1.).a<0.39 {discard;}
    if i.kind==53u || i.kind==3u || i.kind==5u || i.kind==6u || i.kind==7u || i.kind==8u {discard;}
}
fn read_shadow(depth:texture_depth_2d,ls:vec4f,bias:f32)->f32{
    let xy=ls.xy*vec2f(0.5,-0.5)+0.5;
    let d=ls.z-bias;
    let texel=1./vec2f(textureDimensions(depth));
    if scene.lens.w>0.5 {
        return textureSampleCompareLevel(depth,pcf,xy,d);
    }
    // Kleine verteilte Stichprobe für die Entfernung zum Schattenwerfer.
    let size=vec2i(textureDimensions(depth));
    let idx=vec2i(xy*vec2f(size));
    let caster=textureLoad(depth,clamp(idx,vec2i(0),size-vec2i(1)),0);
    let radius=1.28+min(2.2,max(0.,d-caster)*51.);
    var sum=0.;
    for(var j=0; j<12;j++){
        let angle=f32(j)*2.399963;
        let delta=vec2f(cos(angle),sin(angle))*sqrt((f32(j)+0.5)/12.);
        sum+=textureSampleCompareLevel(depth,pcf,xy+delta*texel*radius,d);
    }
    return sum/12.;
}
fn falloff(v:vec4f)->f32{
    let a=abs(v.xyz);
    return 1.-smoothstep(0.84,0.98,max(max(a.x,a.y),abs(a.z*2.-1.)));
}
fn visibility(p:vec3f,n:vec3f)->f32{
    let far=scene.light*vec4f(p+n*0.019,1.);
    let near=scene.close_light*vec4f(p+n*0.003,1.);
    let c=falloff(near);
    var value=1.;
    if scene.lens.w<1.5 && c<1. && falloff(far)>0. {
        value=mix(1.,read_shadow(shadows,far,0.000115),falloff(far));
    }
    if c>0. {
        value=mix(value,read_shadow(close_shadows,near,0.00009),c);
    }
    return value * sun_patch(p);
}
fn hash(p:vec2f)->f32{
    var t=fract(vec3f(p.xyx)*0.1031);
    t+=dot(t,t.yzx+33.33);
    return fract((t.x+t.y)*t.z);
}
fn contact(p:vec3f)->f32{
    var ao=1.;
    for(var k=0u;k<8u;k++){
        let s=scene.sleds[k];
        let shape=select(vec2f(2.04,1.26),vec2f(1.43,1.89),scene.lens.y>0.);
        let offset=(p.xz-s.xz)*shape;
        let d=dot(offset,offset);
        ao=min(ao,1.-0.64*max(0.,1.-s.w)*max(0.,1.-d)*max(0.,1.-d));
    }
    return ao;
}

fn lin(c:vec3f)->vec3f{return c*c;}
fn gamma(c:vec3f)->vec3f{return sqrt(max(vec3f(0.),c));}
fn lumin(c:vec3f)->f32{return dot(c,vec3f(0.2126,0.7152,0.0722));}
fn noise(p:vec2f)->f32{
    let id=floor(p);let a=fract(p);let t=a*a*(3.-2.*a);
    return mix(mix(hash(id),hash(id+vec2f(1.,0.)),t.x),mix(hash(id+vec2f(0.,1.)),hash(id+1.),t.x),t.y);
}
// Feine Fels- und Waldmuster verlieren oberhalb der Pixelauflösung
// weich ihren Kontrast. Jede Frequenz wird unabhängig gefiltert.
fn terrain_noise(uv:vec2f)->f32{
    let dx=dpdx(uv);
    let dy=dpdy(uv);
    let size=max(dot(dx,dx),dot(dy,dy));
    return mix(noise(uv),0.5,smoothstep(0.25,2.25,size));
}
@fragment fn mist_f(i:Pixel)->@location(0) vec4f{
    if i.kind==3u {
        let net=catch_net(i);
        let fade=select(f32(i.lod)/256.,1.,i.lod==0u);
        return vec4f(net.rgb,net.a*fade);
    }
    if i.kind==54u {
        // Feiner Triebschnee. Die langen Fasern ziehen mit der Böe,
        // während sich der lockere Rand in kleinen Wirbeln auflöst.
        let h=i.uv.y;
        let u=i.uv.x;
        let grain=i.col.x+17.3*i.col.y;
        let eddy=noise(vec2f(grain*0.39,h*3.1+i.col.y));
        let v=h+0.18*(eddy-0.5)+0.029*i.col.z;
        let thread=noise(vec2f(grain*1.7,v*24.));
        let particle=noise(vec2f(grain*3.8,v*63.));
        let skirt=smoothstep(0.,0.22,h)*(1.-smoothstep(0.19,1.,h));
        let fade=smoothstep(0.,0.12,u)*(1.-smoothstep(0.61,1.,u));
        let dist=distance(scene.eye.xyz,i.p);
        let weight=skirt*fade*smoothstep(1.4,5.6,dist)*i.col.a;
        let streaks=smoothstep(0.37,0.78,thread*0.55+eddy*0.45);
        let a=weight*(0.045+0.78*streaks)*(0.47+particle);
        let back=smoothstep(0.05,0.86,dot(normalize(i.p-scene.eye.xyz),scene.sun.xyz));
        let tint=mix(vec3f(1.04,1.18,1.35)+sun_patch(i.p)*(vec3f(0.41,0.34,0.26)+back*vec3f(0.31,0.21,0.10)),
                     vec3f(0.81,0.94,1.19),scene.daylight.y);
        // Am Fuß der Verwehung bleibt ein kühler, durchlässiger Saum.
        let foot=1.-smoothstep(0.05,0.30,v);
        let shade=mix(vec3f(0.49,0.62,0.79),vec3f(0.26,0.37,0.54),scene.daylight.y);
        return vec4f(mix(tint,shade,foot), min(0.47,a));
    }
    if i.kind==51u {
        // Verdichtete Rille, aufgeworfener Schnee und quer verwischter Abrieb.
        let slip=abs(i.col.y);
        let grain=noise(i.p.xz*26.)-0.5;
        let u=i.uv.x+grain*(0.045+0.14*slip);
        let x=abs(u);
        let floorMask=1.-smoothstep(0.22+0.28*slip,0.65,x);
        let groove=1.-smoothstep(0.04,0.21,abs(u+0.34*clamp(7.*i.col.y,-1.,1.)));
        let ridge=1.-smoothstep(0.04,0.26,abs(x-0.70));
        let cut=(floorMask*(0.245-0.122*slip)+groove*0.095*(1.-slip))*(1.+grain*(0.18+1.04*slip));
        let rim=ridge*(0.28+0.13*i.col.z)*(0.78+0.22*u+0.42*u*i.col.y)*(1.+grain*0.5);
        let snow=select(vec3f(1.05,1.08,1.13),vec3f(0.50,0.61,0.80),scene.daylight.y>0.5);
        let tint=mix(vec3f(0.055,0.112,0.183),snow,rim/max(0.0001,cut+rim));
        return vec4f(tint,(cut+rim)*i.col.x*i.col.a);
    }
    let q=i.uv*2.-1.;
    if i.n.z>=100. {return edge_mist(i,q);}
    if i.n.z < -10. {
        let r=length(q);
        let glint=exp(-abs(q.x)*78.)*exp(-abs(q.y)*10.)+exp(-abs(q.y)*90.)*exp(-abs(q.x)*5.);
        let intensity=0.4*exp(-4.6*r)+0.87*exp(-18.*r)+glint*0.32;
        return vec4f(i.col.rgb,saturate(intensity*i.col.a*(1.-smoothstep(0.61,1.,r))));
    }
    let density=max(0.,1.-dot(q,q));
    let turbulence=0.37+0.80*noise(q*3.2+i.n.z)+0.32*noise(q*10.+i.n.z);
    let sunlight=visibility(i.p,vec3f(0.,1.,0.));
    let scattering=mix(vec3f(0.69,0.791,0.936),vec3f(1.11,1.08,1.03),sunlight);
    let alpha=density*density*turbulence*i.col.a;
    return vec4f(i.col.rgb*scattering*select(vec3f(1.),vec3f(0.61,0.72,0.92),scene.daylight.y>0.5),alpha);
}
// Dieselbe HDR-Aufnahme erscheint in Himmel und Brillenglas. Ihr heller
// Bereich folgt dem Azimut der Sonne. Die obere Hälfte ist equirektangular.
fn cloud_color(d:vec3f)->vec3f{
    let a=atan2(d.x,-d.z)-atan2(scene.sun.x,-scene.sun.z);
    let u=0.595+a*0.159155+0.00023*scene.eye.w;
    let v=0.477-asin(clamp(d.y,0.,0.99999))*0.301;
    return textureSampleLevel(clouds,linear_s,vec2f(u,v),0.).rgb;
}
fn moonlight(d:vec3f) -> vec3f {
    let moon=length(d-normalize(vec3f(-0.74,0.361,-0.678)));
    return vec3f(0.7,0.88,1.)*(exp(-moon*19.)*0.32+0.97*(1.-smoothstep(0.022,0.023,moon)));
}
// Levi Black. Zwei versetzte Lichtvorhänge mit unterschiedlicher Höhe.
// Nur der nähere wirft eine große, langsam wandernde Falte.
fn aurora_sheet(az:f32, altitude:f32, t:f32, layer:f32) -> vec3f {
    let a=az+layer*2.37;
    let dist=vec2f(az+0.019+0.128*sin(0.048*t), (altitude-0.15)*2.12);
    let angle=-(1.26+0.39*cos(0.092*t))*exp(-dot(dist,dist)*25.)*(1.-layer);
    let cs=cos(angle);
    let sn=sin(angle);
    let crease=vec2f(dot(dist,vec2f(cs,-sn)),dot(dist,vec2f(sn,cs)))-dist;

    // Die vorhandene nahtlose Wolkentextur liefert drei Detailstufen.
    // Die feinen Strahlen behalten ihre Richtung, wenn sich die Basis faltet.
    let flow=vec2f(a*0.195+t*0.0014,0.153+0.002*t+0.16*layer);
    let wave=textureSampleLevel(cloud_field,cloud_sampler,flow,2.4).r-0.5;
    let u=a+crease.x+0.071*sin((a+crease.x)*7.4+t*0.082)+0.084*wave;
    let eddy=vec2f(u*0.53-t*0.002,0.874+0.001*t);
    let meander=textureSampleLevel(cloud_field,cloud_sampler,eddy,1.1).rg-0.5;
    let drift=0.019*sin(u*11.7-t*0.077)+0.007*sin(25.1*u+0.094*t);
    let wavefront=0.149-0.072*sin(4.01*u+0.65+0.4*sin(t*0.064))+drift+wave*0.081+0.022*meander.x;
    let base=wavefront*mix(1.,0.72,layer);
    let h=(altitude+crease.y/2.12-base)/max(0.115,base);
    let striation=vec2f(a*1.41+0.103*wave+t*0.0043,0.51-0.002*t+0.004*h);
    let rays=textureSampleLevel(cloud_field,cloud_sampler,striation,0.7).rg-0.5;
    let folds=saturate(0.53+wave*0.86+meander.x*0.56+0.21*cos(u*18.+t*0.132));
    let filaments=max(0.21,1.+rays.x*0.88+rays.y*1.12+meander.y*0.48);
    let energy=(0.04+1.08*folds*folds)*mix(1.,0.48,layer);

    // Schmale grüne Unterkante, blassere Nebenfalte und violette Spitzen.
    let core=smoothstep(-0.165,0.041,h)*exp(-max(0.,h)*3.85);
    let tail=smoothstep(0.,0.31,h)*exp(-max(0.,h-0.31)*1.84);
    let haze=exp(-abs(h-0.11)*2.65);
    let fold=h-0.23-0.34*sin(u*6.7+0.1*t)-0.25*meander.x;
    let twin=smoothstep(-0.16,0.1,fold)*exp(-max(0.,fold)*3.9);
    let green=mix(vec3f(0.038,0.75,0.54),vec3f(0.18,0.9,0.29),folds);
    let shaft=mix(vec3f(0.038,0.323,0.198),vec3f(0.415,0.073,0.505),smoothstep(0.15,0.84,h))*tail;
    let light=green*core+vec3f(0.02,0.37,0.242)*twin;
    return energy*(light*mix(1.,filaments,0.69)+shaft*filaments + vec3f(0.007,0.185,0.17)*haze);
}
fn levi_sky(d:vec3f, cloud_cover:f32) -> vec3f {
    let t=scene.eye.w;
    let y=max(0.,d.y);
    let clear=1.-scene.cloud_layer.w;
    let cover=smoothstep(0.3,0.88,cloud_cover);
    let horizon=exp(-abs(d.y)*12.);
    var sky=mix(vec3f(0.042,0.068,0.129),vec3f(0.009,0.021,0.058),smoothstep(-0.04,0.48,y));
    sky+=vec3f(0.048,0.033,0.028)*horizon;

    // Den Sternkern bei großen Bildpunkten verbreitern und abschwächen.
    let skyUV=d.xz/(1.03+y)*330.;
    let cell=floor(skyUV);
    let starlight=hash(cell);
    let point=fract(skyUV)-0.5;
    let pixel=fwidth(skyUV);
    let spread=1.+2.8*dot(pixel,pixel);
    let star=smoothstep(0.976,1.,starlight)*exp(-34.*dot(point,point)/spread)/spread;
    sky+=vec3f(0.55,0.7,0.88)*star*smoothstep(0.035,0.23,y)*clear;
    sky+=moonlight(d)*clear;

    // Blickrichtung im Weltraum relativ zum leicht geneigten Magnetfeld.
    // Am Horizont, über dem Zenit und an der Azimutnaht weich ausblenden.
    if y>0.008 && y<0.92 && clear>0. {
        let az=atan2(-d.z-0.184*y,-d.x+0.125*y);
        let fade=smoothstep(0.008,0.075,y)*(1.-smoothstep(0.62,0.92,y))*(1.-smoothstep(1.91,2.9,abs(az)));
        let aurora=aurora_sheet(az,y,t,0.)+aurora_sheet(az,y,t,1.);
        sky+=aurora*fade*clear*clear*(1.-0.54*cover);
    }
    return sky+vec3f(0.028,0.043,0.082)*(cover+scene.cloud_layer.w);
}
fn sky_color(d:vec3f)->vec3f{
    let cloud=cloud_color(d);
    if scene.sun.w==15. && scene.daylight.y>0.5 { return levi_sky(d,cloud.r); }
    let cold=vec3f(0.051,0.215,0.456);
    let atmospheric=vec3f(0.782,0.848,0.939);
    let horizon=exp(-max(0.,d.y)*5.35);
    var skyline=1.;
    let skyDome=mix(cold,vec3f(0.37,0.604,0.847),exp(-max(0.,d.y)*2.12));
    let diffuse=mix(skyDome,cloud*vec3f(0.87,1.,1.16),0.34);
    let silver=smoothstep(0.54,0.968,cloud.r);
    let soft=mix(diffuse,mix(cloud,vec3f(1.09,1.055,1.026),silver*0.78),smoothstep(0.43,0.78,cloud.r));
    let nonblue=mix(soft,atmospheric,0.78*horizon);
    // Das HDR liefert dünne Schleier und Himmelsfarbe über der tieferen Wolkenbank.
    var c=mix(mix(skyDome,nonblue,0.46),atmospheric,1.-smoothstep(-0.035,0.154,d.y));
    if scene.sun.w==0. {
        // Nur den fernen Grat hinter das Kitzbüheler Gelände setzen.
        // Gleiche Winkelabstände erhalten die Proportionen beim Einlenken.
        let u=0.509+0.67*atan2(d.x,-d.z);
        let v=0.395-asin(clamp(d.y,-0.98,0.98))*1.71;
        let edge=1.-smoothstep(0.31,0.43,abs(u-0.5));
        let band=smoothstep(0.19,0.266,v)*(1.-smoothstep(0.465,0.58,v));
        if edge*band>0. {
            let bg=textureSampleLevel(panorama,linear_s,vec2f(u,v),0.).rgb;
            let haze=1.-smoothstep(0.315,0.351,v);
            let sky=smoothstep(0.116,0.184,bg.b-bg.r+0.065*haze);
            let depth=0.46+0.23*smoothstep(0.27,0.53,v);
            let mountain=mix(bg*vec3f(0.94,1.,1.02),vec3f(0.481,0.593,0.743),depth);
            skyline=1.-edge*band*(1.-sky);
            c=mix(mountain,c,skyline);
        }
    }
    if (scene.sun.w==2. && scene.daylight.z<0.5 || scene.sun.w==3. && scene.daylight.z<0.5) {
        c=mix(c*vec3f(1.09,0.997,0.978),vec3f(1.0,0.789,0.666),0.67*exp(-abs(d.y)*5.));
    }
    if scene.daylight.y>0.5 {
        let dusk=mix(vec3f(0.57,0.484,0.639),vec3f(0.115,0.219,0.42),smoothstep(0.01,0.31,d.y));
        var night=mix(dusk,vec3f(0.014,0.047,0.142),smoothstep(0.19,0.86,d.y));
        if scene.daylight.w>0.5 {
            // Dunkler Nachthimmel mit warmem Lichtschein aus dem Tal.
            night=mix(vec3f(0.066,0.073,0.126),vec3f(0.003,0.009,0.031),smoothstep(-0.02,0.62,d.y));
            night+=vec3f(0.13,0.061,0.024)*exp(-abs(d.y+0.035)*18.);
        }
        let stars=d.xz/(1.03+d.y)*401.;
        let speck=1.-smoothstep(0.018,0.235,length(fract(stars)-0.5));
        let star=smoothstep(0.985,1.,hash(floor(stars)))*speck*smoothstep(0.10,0.49,d.y);
        let glow=moonlight(d);
        return night+glow+select(vec3f(0.15,0.14,0.185),vec3f(0.025,0.033,0.056),scene.daylight.w>0.5)*smoothstep(0.36,0.95,cloud.r)+star*0.52;
    }
    if scene.sun.w==4. {
        let snowCloud=vec3f(0.933,0.957,0.993);
        let overhead=mix(vec3f(0.07,0.317,0.62),snowCloud,smoothstep(0.255,0.825,cloud.r));
        c=mix(overhead,vec3f(0.833,0.897,0.957),exp(-max(0.,d.y)*7.));
    }
    if scene.sun.w==5. && scene.daylight.z<0.5 {
        let alpenglow=mix(vec3f(1.0,0.727,0.514),vec3f(0.86,0.905,0.98),smoothstep(0.01,0.32,d.y));
        let blue=mix(vec3f(0.113,0.386,0.79),vec3f(0.029,0.125,0.347),smoothstep(0.11,0.92,d.y));
        c=mix(blue,alpenglow,exp(-max(0.,d.y)*6.8)+0.23*smoothstep(0.38,0.8,cloud.r)*smoothstep(0.08,0.25,d.y));
    }
    if scene.sun.w==6. && scene.daylight.z<0.5 {
        let north=mix(vec3f(0.033,0.185,0.408),vec3f(0.36,0.675,0.922),exp(-max(0.,d.y)*3.3));
        let ribbons=smoothstep(0.31,0.85,cloud.r)*0.43;
        c=mix(mix(north,vec3f(0.887,0.938,0.985),ribbons),vec3f(0.858,0.905,0.944),exp(-max(0.,d.y)*10.));
    }
    if scene.sun.w>=7. && scene.daylight.z<0.5 {
        var top=vec3f(0.011,0.107,0.302);
        var edge=vec3f(0.653,0.816,0.976);
        var mistColor=vec3f(0.98,0.979,0.939);
        if scene.sun.w==8. {
            top=vec3f(0.112,0.191,0.391);
            edge=vec3f(0.991,0.649,0.474);
            mistColor=vec3f(0.909,0.735,0.713);
        }
        if scene.sun.w==9. {top=vec3f(0.029,0.219,0.494);edge=vec3f(0.936,0.862,0.763);}
        if scene.sun.w==10. {top=vec3f(0.133,0.29,0.527);edge=vec3f(0.807,0.883,0.952);}
        if scene.sun.w==11. {top=vec3f(0.045,0.186,0.498);edge=vec3f(0.915,0.962,0.994);}
        let veil=smoothstep(0.28,0.755,cloud.r)*(0.29+0.24*select(0.,1.,scene.sun.w==10.));
        let baseSky=mix(top,edge,exp(-max(0.,d.y)*5.35));
        c=mix(baseSky,mistColor,veil*smoothstep(-0.02,0.16,d.y));
    }
    let radius=saturate(dot(scene.sun.xyz,d));
    let warm=1.-smoothstep(0.2,0.39,scene.sun.y);
    let sunlight=mix(vec3f(1.09,0.922,0.704),vec3f(1.24,0.77,0.45),warm);
    let azure=mix(vec3f(0.036,0.269,0.608),vec3f(0.768,0.89,0.997),horizon);
    c=mix(c,azure,scene.daylight.x*0.86*skyline);

    // Gleicher Strahlenschnitt wie am Boden. Am Horizont wird die Schicht
    // über die Pixelausdehnung gefiltert, damit sie beim Lenken ruhig bleibt.
    let uv=cloud_uv(scene.eye.xyz,d);
    let footprint=length(fwidth(uv))*512.;
    let lod=clamp(log2(max(footprint,1.)),0.,5.);
    let delta=layer_depth(d);
    var skyLight=vec3f(0.);
    var gap=1.;
    // Fünf Höhen durch dieselbe Schicht. Die Unterseite empfängt
    // Himmelslicht, an der Sonnenseite leuchten die oberen Flanken.
    for (var j=-2; j<=2; j+=select(1,2,scene.lens.w>1.5)) {
        let h=f32(j)*0.5;
        let cell=uv+h*delta;
        let volume=textureSampleLevel(cloud_field,cloud_sampler,cell,lod);
        let folds=textureSampleLevel(cloud_field,cloud_sampler,4.3*cell+0.07*h,lod+2.).g-0.5;
        let density=volume.r+folds*0.19-0.09*h*h;
        let mask=cloud_opacity(density);
        let shade=volume.a;
        let direct=(1.-cloud_opacity(shade-0.055*h))*(1.-0.68*scene.cloud_layer.w);
        let scatter=saturate(0.55+0.39*h+0.49*(volume.g-0.5)+0.49*folds);
        let base=mix(vec3f(0.437,0.532,0.682),vec3f(0.836,0.87,0.943),scatter);
        let rim=(1.-mask)*pow(radius,7.);
        let bank=base+sunlight*(0.075+0.41*direct+0.31*rim)*(0.65+0.35*scatter);
        let absorb=mask*(0.49-0.19*h*h)*select(1.,1.44,scene.lens.w>1.5);
        skyLight+=bank*(gap*absorb);
        gap*=1.-absorb;
    }
    let cover=smoothstep(0.044,0.24,d.y)*skyline;
    c+=sunlight*pow(radius,6.)*0.175*skyline;
    c=mix(c,c*gap+skyLight,cover);
    let beam=sun_patch(scene.eye.xyz)*skyline;
    let disk=smoothstep(0.999964,0.999992,radius);
    c+=sunlight*beam*(0.345*pow(radius,46.)+0.37*pow(radius,670.)+0.62*pow(radius,4210.)+2.55*disk);
    let mistCover=saturate(scene.weather.z*1.52+scene.weather.w*scene.daylight.z*0.56);
    let skyMist=vec3f(0.753,0.834,0.906)+vec3f(0.062)*(cloud.r-0.42);
    return mix(c,skyMist,mistCover);
}
fn env(d:vec3f)->vec3f{
    // Reflektierte Schneekante und bewaldete Hänge im Visier.
    let azimuth=atan2(d.x,-d.z);
    let skyline=0.051+0.082*sin(azimuth*3.)+0.068*noise(d.xz*4.9)+0.029*noise(d.xz*27.);
    let gap=d.y-skyline;
    let tree=noise(d.xz*119.)*0.088;
    let snowline=vec3f(0.74,0.86,0.975)*mix(0.74,1.,smoothstep(-0.6,0.,gap));
    let treeline=mix(vec3f(0.032,0.066,0.097),vec3f(0.20,0.278,0.32),tree*9.);
    let hills=mix(snowline,treeline,smoothstep(-0.19,-0.148,gap-tree));
    let above=mix(vec3f(0.98,0.95,0.85),vec3f(0.11,0.26,0.50),smoothstep(-0.05,0.80,gap));
    return mix(hills,above,smoothstep(-0.016,0.009,gap-tree));
}
// Unreal Geometry Script tastet alle 2 m je 33 Punkte ab. Im Atlas liegt
// pro Strecke eine Spalte mit zwei zusätzlichen Messpunkten je Pistenrand.
// Die direkte Sonne und das sichtbare Himmelslicht wirken getrennt.
fn terrain_at(coord:vec2f, width:f32)->vec2f{
    let lateral=coord.x*14./max(width,0.01);
    let at=vec2f(scene.sun.w*33.+16.5+clamp(lateral,-16.,16.),clamp(coord.y*0.5+0.5,0.5,2303.5));
    let tex=textureSampleLevel(terrain_light,linear_s,at/vec2f(textureDimensions(terrain_light)),0.);
    let direct=tex.r;
    let sun=mix(1.,direct,0.94*(1.-scene.daylight.y));
    return mix(vec2f(sun,tex.a),vec2f(1.),smoothstep(14.,17.,abs(lateral)));
}
fn snow_lighting(n:vec3f, vis:f32, hot:f32, scatter:f32)->vec3f{
    let diffuse=max(0.,dot(n,scene.sun.xyz));
    var rebound=vec3f(0.132,0.212,0.339)+vec3f(0.080,0.110,0.145)*max(n.y,0.);
    var light=select(vec3f(1.247,1.039,0.779),vec3f(1.68,1.055,0.59),scene.sun.w==3. && scene.daylight.z<0.5);
    if scene.daylight.y<0.5 {
        // Im Schatten dominiert der blaue Himmel. Bei geschlossener Decke
        // kommt mehr neutrales Streulicht aus dem ganzen Himmelshalbraum.
        let warm=1.-smoothstep(0.21,0.38,scene.sun.y);
        light=mix(vec3f(1.62,1.285,0.887),vec3f(1.94,1.292,0.68),warm);
        let sky=vec3f(0.18,0.267,0.433);
        rebound=mix(sky,vec3f(0.396,0.497,0.615),scene.cloud_layer.w)*(0.72+0.28*max(n.y,0.));
    }
    return gamma(rebound*(0.88+0.12*n.y)+vis*light*(0.052+0.946*diffuse+hot+scatter));
}
fn lit(base:vec3f,n:vec3f,vis:f32)->vec3f{
    let diffuse=max(0.,dot(n,scene.sun.xyz));
    let sky=vec3f(0.329,0.395,0.488)+vec3f(0.172,0.182,0.204)*n.y;
    let bounce=vec3f(0.213,0.208,0.22)*max(0.,-n.y)+vec3f(0.14,0.112,0.089)*max(0.,n.z);
    let sun=mix(vec3f(1.53,1.12,0.744),vec3f(1.29,1.027,0.794),scene.daylight.y);
    return gamma(lin(base)*(sky+bounce+sun*(diffuse+0.026)*vis));
}

// Beide Durchgänge liegen im Schneenetz. Nach der Beleuchtung bleibt die
// zuschaltbare Spur unter Flutlicht und bei Tag gleich gut erkennbar.
fn slalom_line(snow_color:vec3f,i:Pixel)->vec3f{
    var c=snow_color;
    let uv=i.uv;
    let guide=scene.slalom_guide;
    let ahead=uv.y-guide.x;
    let lateral=abs(uv.x-select(i.col.r,i.col.b,scene.piste.w>0.5));
    let finish=1.-smoothstep(-0.4,0.,uv.y-scene.jumps.x);
    let visibility=smoothstep(-0.55,0.65,ahead)*(1.-smoothstep(10.,25.,ahead))*finish;
    let amber=vec3f(1.,0.715,0.025)*(0.81+0.19*saturate(c.g));
    let ink=vec3f(0.045,0.115,0.185);
    // Bei geschlossenen Toren liegt die Linie längs zwischen beiden Stangen.
    let vertical=guide.w<0.;
    let across=abs(uv.x-guide.z);
    let along=uv.y-guide.y;
    let gate=select(abs(along),across,vertical);
    let inside=select(across,abs(along-0.5*guide.w),vertical);
    let span=select(guide.w,-0.5*guide.w,vertical);
    if inside<span && guide.y-guide.x<25. {
        let fade=1.-smoothstep(14.,25.,guide.y-guide.x);
        let dash=fade*(1.-smoothstep(0.28,0.35,abs(fract(inside/0.49+0.5)-0.5)));
        c=mix(c,ink,0.51*dash*(1.-smoothstep(0.123,0.193,gate)));
        c=mix(c,amber,0.92*dash*(1.-smoothstep(0.066,0.115,gate)));
    }
    let soft=1.-smoothstep(0.32,0.61,lateral);
    let edge=1.-smoothstep(0.33,0.39,lateral);
    let middle=1.-smoothstep(0.255,0.295,lateral);
    let stripe=abs(fract((uv.y+1.08*lateral)/3.3)-0.5)*3.3;
    let arrow=(1.-smoothstep(0.092,0.146,stripe))*(1.-smoothstep(0.21,0.272,lateral));
    c=mix(c,amber,0.28*visibility*soft);
    let stripe_color=mix(mix(ink,amber,middle),ink,0.94*arrow);
    c=mix(c,stripe_color,visibility*edge*(0.68+0.18*middle));
    return c;
}
// Entfernte Kuppen und Mulden folgen derselben Sonne und dem gleichen
// Schattenatlas wie die Nahaufnahme. Die Farblinien auf Pixelbreite filtern.
fn distant_snow(i:Pixel,n:vec3f)->vec3f {
    let terrain=terrain_at(i.uv,i.col.w);
    let direct=terrain.x*sun_patch(i.p);
    let ambient=mix(0.48+0.52*terrain.y,1.,direct*0.63);
    let edge=smoothstep(i.col.w-1.6,i.col.w+0.42,abs(i.uv.x));
    let shade=snow_lighting(n,direct,0.,0.);
    let back=select(0.,0.086*(1.-direct),scene.daylight.w==0.);
    let line=abs(i.uv.x-i.col.r)-i.col.b;
    let pixel=max(0.23,0.5*fwidth(line));
    let ink=0.56*min(1.,0.25/pixel)*(1.-smoothstep(0.,1.4*pixel,abs(line)))
        *smoothstep(7.,20.,i.uv.y)*(1.-smoothstep(-scene.piste.w-20.,-scene.piste.w,i.uv.y));
    let tint=mix(vec3f(0.966,0.987,1.),vec3f(0.013,0.423,0.76),ink);
    return (shade+back)*tint*ambient*(1.-0.122*edge-0.084*abs(n.x));
}

// Tore und Absprungmarken haben bei jeder Grafikstufe dieselbe Lage.
fn slope_paint(i:Pixel,piste:vec2f,axis:f32,wind:vec2f,grain:vec2f,marks:vec2f,micro:vec2f,cuts:vec3f)->vec3f {
    let uv=i.uv;
    let x=abs(uv.x);
    let s=uv.y;
    let diff=piste.x;
    let width=i.col.w;
    let dye=smoothstep(0.038,0.174,abs(x-width+1.27+0.082*wind.x+0.20*grain.y));
    var tint=mix(vec3f(1.),vec3f(0.203,0.53,0.82),(1.-dye)*(0.64+0.38*micro.x));
    if scene.piste.w<0. {
        // Auf allen Abfahrten folgen die gesprühten Linien den Torstangen.
        // i.col.r ist die Mitte, i.col.b die interpolierte halbe Torbreite.
        let spray=textureSample(snow,linear_s,piste*vec2f(0.59,0.86)).rg*2.-1.;
        let hand=0.079*sin(0.73*s)+0.097*sin(0.31*s+0.27*diff);
        let lateral=abs(axis+hand+0.139*wind.x+0.075*grain.y+0.052*spray.x);
        let line=abs(lateral-i.col.b);
        let sides=0.69*(1.-smoothstep(0.043,0.27+0.11*marks.r,line))
            +0.31*(1.-smoothstep(0.07,0.57+0.18*wind.r,line));
        let stroke=s+0.065*wind.y+0.07*grain.x+0.11*sin(0.61*uv.x);
        // Bis zur letzten Querlinie am aktuellen Sprung bleiben. Auch
        // bei dicht aufeinander folgenden Kanten liegt die nächste noch vor uns.
        let jump=scene.jumps;
        let lip=select(select(jump.x,jump.y,s>jump.x+53.),select(jump.z,jump.w,s>jump.z+53.),s>jump.y+53.);
        let ds=stroke-lip;
        let crossLine=min(min(abs(ds),abs(ds-16.)),min(abs(ds-32.),abs(ds-51.)));
        let band=(1.-smoothstep(0.08,0.49,crossLine))*(1.-smoothstep(i.col.b-0.18,i.col.b+0.01,lateral));
        let tick=abs(fract(ds/7.+0.5)-0.5)*7.;
        let approach=smoothstep(-27.,-23.,ds)*(1.-smoothstep(-6.,-4.,ds));
        let marksAtLip=approach*(1.-smoothstep(0.05,0.3,tick))*(1.-smoothstep(0.45,0.95,line));
        let paint=max(sides,max(0.82*marksAtLip,band*0.84))*smoothstep(7.,20.,s)*(1.-smoothstep(-scene.piste.w-20.,-scene.piste.w,s));
        tint=vec3f(0.966,0.987,1.)*mix(vec3f(1.),vec3f(0.013,0.423,0.76),saturate(paint*(0.82+0.21*wind.y+0.49*micro.x+0.11*spray.y-0.24*cuts.x)));
    }
    return tint;
}

fn flag_color(uv:vec2f,n:vec3f,p:vec3f,view:vec3f)->vec3f {
    let sun=scene.sun.xyz;
    var c:vec3f;
    let red=vec3f(0.747,0.008,0.037);
    let blue=vec3f(0.009,0.049,0.196);
    let white=vec3f(0.953,0.979,1.);
    if scene.sun.w==7. {
        c=select(red,white,fract(uv.y*6.5)>=0.5);
        if uv.x<0.44 && uv.y<7./13. {
            let stars=uv*vec2f(25.,16.7);
            let grid=floor(stars);
            let mark=length(fract(stars)-0.5);
            c=mix(blue,white,(1.-smoothstep(0.18,0.34,mark))*(1.-step(0.45,fract((grid.x+grid.y)*0.5))));
        }
    } else if scene.sun.w==8. {
        let dist=min(abs(uv.x*22.-8.),abs(uv.y*16.-8.));
        c=select(select(blue,white,dist>1.),red,dist>2.);
    } else if scene.sun.w==15. {
        c=select(white,blue,abs(uv.x-0.36)<0.085 || abs(uv.y-0.5)<0.135);
    } else if scene.sun.w==1. || scene.sun.w==5. || scene.sun.w==6. || scene.sun.w==16. || scene.sun.w==17. {
        let q=abs(uv-vec2f(0.5));
        let crossEdge=max(min(q.x,q.y)-0.10,max(q.x,q.y)-1./3.);
        let aa=clamp(0.5*fwidth(crossEdge),0.001,0.06);
        c=mix(white,red,smoothstep(-aa,aa,crossEdge));
    } else if scene.sun.w==4. {
        c=select(select(vec3f(0.038,0.052,0.072),red,uv.y>1./3.),vec3f(1.,0.74,0.061),uv.y>2./3.);
    } else if scene.sun.w==0. || scene.sun.w==11. || scene.sun.w==12. || scene.sun.w==13. || scene.sun.w==18. {
        c=select(red,white,abs(uv.y-0.5)<1./6.);
    } else {
        let left=select(blue,vec3f(0.003,0.297,0.157),scene.sun.w!=10.);
        c=select(select(left,white,uv.x>1./3.),red,uv.x>2./3.);
    }
    // Durchscheinendes Tuch mit doppelt gelegtem Saum, beidseitig lesbar.
    let hem=min(min(uv.y,1.-uv.y),min(uv.x*0.52,1.-uv.x));
    let fold=abs(dot(n,sun))*sun_patch(p);
    c*=0.69+0.29*fold+0.09*abs(dot(n,view))-0.12*(1.-smoothstep(0.007,0.021,hem));
    return c;
}
fn ski_graphic(k:u32,color:vec3f)->vec3f {
    var base=color;
    let local=base.xy-vec2f(0.5);
    let edge=abs(local.x);
    let aa=clamp(fwidth(local.x)*0.66,0.00025,0.012);
    let carbon=vec3f(0.062,0.088,0.135);
    let paint=vec3f(0.96,0.972,1.);
    var pigment=carbon;
    if k==27u {
        let stripe=1.-smoothstep(0.009-aa,0.009+aa,abs(edge-0.022));
        pigment=mix(carbon,vec3f(1.,0.64,0.053),stripe);
    }else if k==28u {
        let grid=sin(local*98.1748);
        let d=grid.x*grid.y;
        let smoothness=clamp(fwidth(d),0.018,1.);
        pigment=mix(carbon,paint,smoothstep(-smoothness,smoothness,d));
    }else{
        pigment=mix(paint,vec3f(0.94,0.051,0.069),smoothstep(0.024-aa,0.024+aa,edge));
    }
    base=pigment*base.z;
    return base;
}
fn chevron(uv:vec2f,p:vec3f,n:vec3f,base:vec3f)->vec3f {
    var c=base;
    let q=uv*2.-1.;
    let x=q.x+0.38*abs(q.y)-0.165;
    let edge=min(abs(x-0.435),abs(x+0.435));
    let stripe=(1.-smoothstep(0.115,0.145,edge))*(1.-smoothstep(0.76,0.8,abs(q.y)));
    let rim=smoothstep(0.925,0.96,max(abs(q.x),abs(q.y)));
    c=mix(c,vec3f(0.96),max(stripe,rim))*(0.78+0.22*visibility(p,n));
    return c;
}
fn sign_color(k:u32,uv:vec2f,p:vec3f,base:vec3f)->vec3f {
    var c=base;
    let q=uv*2.-1.;
    if k==4u {
        let peaks=min(abs(abs(q.x+0.23)*1.57-0.38-q.y),abs(abs(q.x-0.20)*1.57-0.53-q.y));
        if peaks<0.135 && q.y<0.37 && abs(q.x)<0.74 {c=vec3f(1.);}
        c*=0.946+0.039*sin(q.x*4.)+0.039*cos(p.x*5.2+p.z*0.22-scene.eye.w*5.8);
        if abs(q.y)>0.88 {c*=0.74;}
    } else {
        let column=floor(uv.y/7.);
        let tile=vec2f((uv.x+column)/4.,uv.y/7.-column);
        let ink=textureSample(banners,linear_s,tile).r;
        c=mix(c,vec3f(0.985),ink);
        let hem=abs(fract(uv.y*4.)-0.5);
        let tension=sin(uv.x*59.+hem*22.+p.z)+0.5*sin(uv.x*117.+p.x);
        let buckle=sin(uv.y*64.+uv.x*8.);
        let wrinkle=noise(vec2f(uv.x*36.,uv.y*42.)+p.xz);
        let frost=smoothstep(0.873,1.,fract(uv.y*4.)+0.147*(wrinkle-0.5));
        let rim=smoothstep(0.464,0.488,hem);
        c*=0.90+0.037*tension+0.042*buckle-0.24*rim-0.15*abs(0.53-wrinkle);
        c=mix(c,vec3f(0.85,0.91,0.96),0.76*frost);
    }
    c*=0.665+0.335*visibility(p,vec3f(0.,1.,0.));
    return c;
}
fn lod_mask(i:Pixel){
    if i.lod!=0u {
        let sample=fract(52.982*fract(dot(floor(i.clip.xy),vec2f(0.06711056,0.00583715))));
        let near=sample<f32(i.lod&255u)/256.;
        if near!=(i.lod<256u) {discard;}
    }
}

@fragment fn fragment(i:Pixel)->@location(0) vec4f{
    // Pro Pixel genau eine Detailstufe. Das Muster bleibt zeitlich fest,
    // der Alphakanal enthält weiterhin ausschließlich die Filmtiefe.
    lod_mask(i);
    if i.kind==46u {discard;} // Eigener Oberkörper in der Helmkamera
    let p=i.p;
    let to_eye=scene.eye.xyz-p;
    let dist=length(to_eye);
    let view=to_eye/dist;
    let sun=scene.sun.xyz;
    let h=normalize(sun+view);
    let uv=i.uv;
    var n=normalize(i.n);
    var base=i.col.rgb;
    // Am äußeren Rand der Schneise geht der präparierte Hang in das
    // umgebende Bergmaterial über, ohne hellen Saum vor dem Tal.
    let margin=abs(uv.x)-i.col.w;
    let snowBank=i.kind==1u && dist>220. && margin>1.6 && scene.daylight.y<0.5;
    let k=select(i.kind,14u,snowBank);
    let depth=saturate(log2(1.+dist)/9.);
    if k==43u || (scene.daylight.y<0.5 && (k==42u || k==40u || k==39u)) {
        if scene.daylight.y>0.5 {
            return vec4f(mix(base*vec3f(0.145,0.193,0.294),vec3f(0.22,0.268,0.399),1.-exp(-dist*0.00042)),depth);
        }
        if k==40u {base=vec3f(0.1,0.19,0.31);}
        if k==39u {base=min(base,vec3f(0.68));}
        let light=0.43+0.42*max(0.,dot(n,sun))*sun_patch(p);
        let color=base*vec3f(0.86,0.93,1.)*light;
        let haze=0.16+0.82*(1.-exp(-dist*0.00036));
        return vec4f(mix(color,vec3f(0.765,0.842,0.943),max(haze,1.-exp(-dist*scene.weather.z*0.013))),depth);
    }
    if k>=27u && k<=29u {
        base=ski_graphic(k,base);
    }
    var c=base;
    let f=saturate(dot(n,view));
    let rim=pow(1.-f,4.);
    let spec=saturate(dot(h,n));
    if k==37u {
        c=flag_color(uv,n,p,view);
    } else if k==1u && dist>=220. {
        c=distant_snow(i,n);
    } else if k==1u {
        let x=abs(uv.x);
        let s=uv.y;
        let width=i.col.w;
        let edge=smoothstep(width-1.6,width+0.42,x);
        let diff=uv.x+0.043*sin(s*0.103)+0.051*sin(s*0.21+uv.x*0.37);
        let piste=vec2f(diff,s);
        let grain=textureSample(snow,linear_s,p.xz*0.111).rg*2.-1.;
        let wind=textureSample(snow,linear_s,piste*vec2f(0.117,0.0212)).rg*2.-1.;
        let marks=textureSample(snow,linear_s,piste*vec2f(0.49,0.0531)).rg*2.-1.;
        let micro=textureSample(snow,linear_s,p.xz*0.771).rg*2.-1.;
        let sheet=noise(piste*vec2f(0.135,0.07));
        // Tangenten aus den Pistenkoordinaten, damit die Rillen der Kurve
        // und der Querneigung folgen. 4 m Relief aus dem Blender-Material.
        let dx=dpdx(uv);
        let dy=dpdy(uv);
        let tangent=dpdx(p)*dy.y-dpdy(p)*dx.y;
        let across=tangent*inverseSqrt(max(1.e-24,dot(tangent,tangent)))*sign(dx.x*dy.y-dx.y*dy.x);
        let along=cross(n,across);
        let soft=scene.weather.y;
        let tiller=(1.-edge)*(1.-soft*0.76)*(1.-smoothstep(12.,57.,dist));
        let path=vec2f(piste.x+0.048*wind.x, s+0.196*wind.y);
        let relief=textureSample(corduroy,linear_s,path*0.25);
        let groom=tiller*(0.6+0.53*sheet);
        let grooves=(relief.rg*2.-1.)*groom;
        let dn=grain*(0.084+edge*0.48)+wind*0.216+marks*0.098+micro*0.095+grooves;
        // Die Belastung konzentriert sich in der Fahrlinie. Ältere Spuren
        // verschwinden unter Neuschnee und laufen zum Pistenrand hin aus.
        let racing_line=select(i.col.r,i.col.b,scene.piste.w>0.5);
        let axis=uv.x-racing_line;
        let pressure=abs(i.bend);
        let traffic=(1.-edge)*(1.-soft*0.79)*(1.-smoothstep(20.,64.,dist));
        let turn=vec2f(axis,s);
        let downhill=scene.daylight.w==0.;
        var cuts=edge_marks(turn,i.bend*traffic,fwidth(turn),wind)*traffic;
        if downhill {
            // Der Schneidgrat bricht beim Lösen ab. Nur kurze Stellen
            // sind tief eingeschliffen, dazwischen bleibt Abrieb liegen.
            let scrape=noise(vec2f(axis*1.65+0.24*s,s*0.42)+0.4*wind);
            cuts*=0.29+0.46*smoothstep(0.24,0.77,scrape);
        }
        let wear=race_wear(uv,axis,dist,pressure);
        // Auf blankem Schnee bleibt wenig von der Riffelung der Pistenraupe.
        // Der weich aufgeschobene Rand fängt dagegen grobe Schneekörner auf.
        let hard=wear.polish*(1.-soft*0.82);
        var flakes=vec3f(0.);
        var pile=0.;
        var bank=wear.bank;
        if downhill {
            // Schiebeschnee nur am belasteten Außengrat. Dasselbe Profil
            // steuert die beweglichen Plättchen in view/snow_chunks.rs.
            let out=sign(i.deposit.x)*axis;
            let load=abs(i.deposit.x)*(1.-edge)*(1.-smoothstep(20.,52.,dist));
            let broken=0.086*wind.x+0.15*marks.y+0.078*micro.x;
            let rim=out-i.deposit.y+broken;
            let breadth=0.64+0.25*wind.y+0.10*grain.y;
            let flank=1.-smoothstep(0.015,breadth,abs(rim));
            let ridge=load*flank;
            let drift=noise(vec2f(0.83*axis,s*0.52)+wind*0.14);
            pile=ridge*(0.23+0.96*smoothstep(0.22,0.79,drift));
            bank=pile;
            let size=max(length(dx),length(dy));
            if dist<30. && size<0.145 {
                // Scharf ausgefahrene Einfahrt, ausgefranste Schübe am
                // Ausgang. Nahes Korn blendet vor dem Flimmern aus.
                let q=uv+0.026*wind+0.008*grain;
                let visible=(1.-smoothstep(0.039,0.145,size))*(1.-smoothstep(13.,30.,dist));
                let loose=visible*(0.084+1.24*pile)*(1.-0.65*hard);
                flakes=loose*crust_relief(q*vec2f(12.7,9.3));
                if size<0.046 && scene.lens.w<0.5 {
                    let fine=crust_relief(vec2f(q.x+q.y,q.y-q.x)*28.3);
                    flakes+=(0.10*visible+loose)*0.63*(1.-smoothstep(0.012,0.046,size))
                        *vec3f(0.707*(fine.x-fine.y),0.707*(fine.x+fine.y),fine.z);
                }
            }
            // Talseitiger Bruch im Grat und verdichtete Spur direkt daneben.
            let face=sign(i.deposit.x)*clamp(5.2*rim,-1.,1.);
            flakes.x+=0.61*pile*face;
            let lip=1.-smoothstep(0.,0.19,abs(rim+0.23));
            flakes.z-=0.138*load*lip*(0.32+0.82*drift);
            cuts*=1.-0.8*flank*load;
        }
        let bump=dn*(1.-0.69*hard+0.42*bank)+vec2f(cuts.z*0.258,0.)-wear.gradient+flakes.xy*0.46;
        let normal=normalize(n+across*bump.x+along*bump.y);
        let terrain=terrain_at(uv,width);
        let light=visibility(p,n)*terrain.x;
        let crystal=hash(floor(p.xz*247.));
        let rough=mix(mix(0.51,relief.a,groom),0.105,hard);
        let gleam=pow(saturate(dot(h,normal)),mix(152.,32.,rough));
        let distant=pow(saturate(dot(h,n)),19.);
        let highlights=(0.22-0.18*rough)*gleam+0.047*distant;
        let scatter=0.052*pow(saturate(dot(-view,sun)),4.);
        let tint=slope_paint(i,piste,axis,wind,grain,marks,micro,cuts);
        let ambient=mix(0.48+0.52*terrain.y,1.,light*0.63);
        let ao=contact(p)*ambient*(1.-0.122*edge-0.084*abs(n.x));
        let sheen=snow_lighting(normal,light,highlights,scatter);
        let trafficPolish=pressure*traffic*(1.-smoothstep(1.1,4.2,abs(axis)))*smoothstep(0.15,0.79,sheet+0.37*marks.r);
        let ice_area=i.col.g*(1.-scene.weather.y)*(1.-0.68*scene.daylight.x);
        let glazing=mix(max(ice_area,0.43*trafficPolish+0.23*cuts.x),1.,scene.weather.x);
        let icePatch=glazing*(1.-edge)*mix(smoothstep(0.13,0.67,sheet+0.14*wind.x),0.92,0.68*scene.weather.x);
        let ice=max(icePatch,saturate(hard*(0.69+0.35*sheet+0.14*marks.x)))*(1.-0.64*bank);
        let fresnel=pow(1.-saturate(dot(view,normal)),4.);
        let polished=mix(sheen*vec3f(0.71,0.854,0.973),env(reflect(-view,normal)),0.075+0.33*fresnel)+gleam*0.28*light;
        c=mix(sheen,polished,ice*0.86)*tint*ao;
        if downhill {
            // Rückstreuung vom hellen Schneefeld gerade im Bergschatten.
            // Das Eis behält seine bläuliche Tiefe. Die Pulverschicht liegt
            // vor allem zwischen den polierten Stellen und auf dem Grat.
            let dust=saturate(0.58+0.22*sheet+0.19*marks.g-0.31*ice);
            let back=mix(vec3f(0.145,0.131,0.099),vec3f(0.174,0.145,0.115),scene.daylight.y)*(1.-0.84*light)*dust;
            c+=back*tint*ao;
            // Die feinen Schatten müssen auch bei Sonne im Weiß bleiben.
            c*=1.-light*(0.023+0.063*pile);
        }
        let glaze=scene.weather.x*(1.-edge);
        c=mix(c,c*vec3f(0.81,0.924,1.024)+vec3f(0.096,0.109,0.128)*(1.-f)*sheet,glaze);
        let reflec=pow(max(0.,dot(reflect(-view,normal),sun)),56.);
        c+=glaze*(0.39*reflec*light+0.051*sheet)*vec3f(0.76,0.93,1.);
        let fromLine=abs(uv.x-racing_line+wind.r*0.14);
        let packed=pressure*(1.-smoothstep(1.34,4.35,fromLine));
        let rut=pressure*smoothstep(1.47,1.76,fromLine)*(1.-smoothstep(1.76,2.1,fromLine));
        let crust=mix(vec3f(1.02,1.028,1.045)+vec3f(0.07*wind.x),vec3f(0.675,0.821,0.94),packed);
        c*=mix(vec3f(1.),crust-vec3f(0.065*rut),scene.weather.y*(1.-edge));
        let pale=sin(diff*2.35)+0.5*sin(5.1*diff+1.13);
        c*=(0.986+0.042*(sheet-0.5)-0.009*pale)*mix(1.,relief.b/0.923,0.71*groom);
        c*=vec3f(1.)-vec3f(0.31,0.274,0.228)*cuts.x+0.164*cuts.y;
        // Lichtkante an der Kuppe, unmittelbar dahinter die dunklere Mulde.
        // Auch im diffusen Flutlicht sind die Lastwechsel dadurch lesbar.
        let loose=bank*(0.87+0.31*marks.y+0.19*micro.y);
        let ridge=0.134*wear.wave-0.16*wear.gradient.y;
        c*=1.+ridge+loose*0.12-0.19*wear.gradient.x+flakes.z;
        c+=vec3f(0.07,0.085,0.109)*loose*smoothstep(0.36,0.88,crystal);
        let scraped=pow(saturate(dot(normal,h)),42.);
        c+=vec3f(0.18,0.21,0.27)*scraped*light*(trafficPolish+0.8*cuts.x+0.64*hard);
        let powder=crystal-0.5;
        let glint=smoothstep(0.975,1.,crystal)*max(0.,sin(dot(view,vec3f(52.,124.,20.))))*0.18;
        c+=(powder*0.043+glint*light)*(1.-smoothstep(6.,24.,dist));
        // Fest im Schnee verankerte Schleifspuren und kleine Harschflächen
        // geben dem Auge auf breiten, gleichmäßig hellen Hängen Maßstab.
        if dist<34. {
            let near=(1.-smoothstep(9.,34.,dist))*(1.-edge);
            let scuff=noise(vec2f(uv.x*2.7+0.38*s,s*1.85)+wind*0.19);
            let cut=smoothstep(0.58,0.96,scuff)*(0.55+0.45*abs(marks.r))*select(1.,0.46,downhill);
            let rib=sin(uv.x*16.+0.7*s+3.1*wind.r)*0.014;
            c*=1.+near*(rib+0.049*marks.g-0.137*cut);
        }
        if dist>145. {
            c=mix(c,distant_snow(i,n),smoothstep(145.,220.,dist));
        }
    } else if k==2u || k==49u || k==12u {
        var b:vec4f;
        if k==2u || k==49u {b=textureSample(forest,linear_s,uv);}else{b=textureSample(branches,linear_s,uv);}
        if b.a<mix(0.34,0.24,smoothstep(52.,145.,dist)){discard;}
        let texel=b.rgb/max(0.73,b.a);
        c=texel*base;
        if k==2u || k==49u {
            let sideLight=dot(normalize(vec2f(view.z,-view.x)),sun.xz);
            let edge=(fract(uv.x*4.)-0.5)*sideLight;
            let sunlit=0.62*smoothstep(0.,0.96,1.-uv.y)+edge*0.69;
            let hue=mix(vec3f(0.57,0.70,0.88),vec3f(1.29,1.15,0.98),saturate((sunlit+0.18)*sun_patch(p)));
            c*=hue*(0.6+0.55*smoothstep(0.,0.83,1.-uv.y));
        }else{
            let sh=visibility(p,vec3f(0.,1.,0.));
            c*=mix(vec3f(0.555,0.66,0.812),vec3f(1.255,1.15,1.044),sh);
        }
        c+=vec3f(0.013,0.022,0.036);
    } else if k==4u || k==9u {
        c=sign_color(k,uv,p,c);
    } else if k==50u {
        // Leuchtsegmente der Rennuhr und die Lampen im Zielstadion.
        c=base*1.26;
    } else if k==19u {
        // Geschirmte LED-Leuchten an der Startschranke.
        let d=length(uv*2.-1.);
        if d>1. { discard; }
        let led=0.93+0.07*sin(uv.y*96.)*sin(uv.x*96.);
        c=base*(1.9-0.8*d)*led+vec3f(0.19)*(1.-d);
    } else if k==18u {
        c=chevron(uv,p,n,base);
    } else if k==5u {
        c=mix(vec3f(0.80,0.843,0.888),base,0.33+0.32*hash(floor(p.xz*70.)));
        c*=0.72+0.28*visibility(p,vec3f(0.,1.,0.));
    } else if k==6u {
        c=snow_lighting(n,visibility(p,n),0.,0.)*(0.73+0.25*uv.x);
    } else if k==7u {
        if (u32(i.clip.x)+u32(i.clip.y))%3u!=0u {discard;}
        c=vec3f(0.066,0.732,0.893);
    } else if k==8u {
        if length(uv-0.5)>0.47 {discard;}
        c=base;
        if scene.weather.w<0.7 && dist<15. {
            let beam=visibility(p,vec3f(0.,1.,0.));
            c*=mix(vec3f(0.68,0.778,0.929),vec3f(1.21,1.16,1.03),beam);
        }
    } else if k==47u || k==48u {
        c=town_material(i,sun,dist);
    } else if k==36u || k==14u {
        let q=p.xz+vec2f(0.73,-0.52)*p.y;
        let grain=terrain_noise(q*0.08)*0.43+terrain_noise(q*0.019)*0.57;
        let longgrain=terrain_noise(vec2f(q.x*0.051,p.y*0.16));
        let high=smoothstep(-680.,-205.,p.y);
        let slope=n.y+0.32*(grain-0.52)+0.13*(longgrain-0.5);
        let cover=smoothstep(0.61,0.78,slope);
        let stone=vec3f(0.21,0.259,0.322)*(0.65+0.81*grain);
        let sunlight=sun_patch(p);
        let brightness=max(0.,dot(n,sun))*sunlight;
        let faceShade=vec3f(0.486,0.615,0.76)+brightness*vec3f(0.73,0.61,0.452);
        let woods=(1.-high)*smoothstep(0.48,0.76,grain+terrain_noise(q*0.39)*0.22)*smoothstep(116.,250.,dist);
        c=mix(stone,faceShade*(0.952+0.083*grain),cover)*(1.-0.51*woods);
        if scene.sun.w==0. {
            // Flanken am Hahnenkamm. UV enthält Grat und Schlagschatten
            // des Höhenmodells. Felsbänder folgen der Falllinie am Hang.
            let ridge=select(uv.x,0.,snowBank);
            let shade=select(uv.y,0.,snowBank);
            let sunlit=sunlight*(1.-0.93*shade);
            let brow=vec2f(p.x+0.44*p.z,-p.y+0.26*p.z);
            let rockMap=textureSample(cliff,linear_s,brow*vec2f(0.0083,0.013)).rgb;
            let fracture=textureSample(cliff_n,linear_s,(brow+q*0.34)*vec2f(0.024,0.012)).rg-0.5;
            let veins=clamp(2.9*lumin(rockMap)-0.25,0.,1.);
            let fissure=veins+0.74*fracture.y+0.66*fracture.x-0.5;
            let incline=n.y+0.16*(grain-0.5)+0.085*(longgrain-0.5)+0.21*fissure-ridge*0.095;
            let cap=smoothstep(0.53,0.746,incline);
            let stoneAlbedo=mix(vec3f(0.135,0.143,0.157),vec3f(0.53,0.47,0.441),veins);
            let face=normalize(n+vec3f(fracture.x,fracture.y,fracture.x*0.31)*mix(1.18,0.32,cap));
            let beam=sunlit*max(0.,dot(face,sun));
            let rock=stoneAlbedo*(vec3f(0.48,0.595,0.72)+vec3f(1.28,1.12,0.96)*beam);
            let snowTint=vec3f(0.43,0.551,0.71)+vec3f(0.79,0.675,0.501)*beam;
            let slopeSnow=snowTint*(0.932+0.092*veins+0.087*grain+0.18*ridge);
            let pattern=terrain_noise(p.xz*0.0032)*0.55+terrain_noise(p.xz*0.018)*0.24+grain*0.21;
            let timberline=1.-smoothstep(-128.,190.,p.y+grain*103.+ridge*138.);
            let canopy=smoothstep(0.39,0.655,pattern+0.06*(1.-n.y))*timberline;
            let needles=terrain_noise(p.xz*0.18+vec2f(p.y*0.05,0.));
            let forest=canopy*smoothstep(-890.,-791.,p.y)*smoothstep(79.,189.,dist)*smoothstep(0.38,0.75,slope);
            let tops=smoothstep(0.24,0.85,0.13*longgrain+0.68*needles+0.27*grain);
            let fir=mix(vec3f(0.054,0.113,0.142),vec3f(0.286,0.36,0.413),tops)*(0.71+0.81*beam);
            c=mix(mix(rock,slopeSnow,cap),fir,forest*0.98);
            c=town_ground(c,p,select(i.col.a,0.,snowBank),dist);
        }
        if (scene.sun.w==2. && scene.daylight.z<0.5 || scene.sun.w==3. && scene.daylight.z<0.5) {
            let strata=terrain_noise(vec2f(q.x*0.009,p.y*0.092+q.x*0.003));
            let limestone=vec3f(0.265,0.221,0.237)*(0.71+0.52*strata+0.46*grain);
            let light=vec3f(0.47,0.56,0.72)+vec3f(0.996,0.587,0.355)*brightness;
            let forestTint=vec3f(0.56,0.58,0.6)*(1.-high)*smoothstep(0.35,0.70,grain+terrain_noise(q*0.45)*0.29)*smoothstep(136.,275.,dist);
            c=mix(limestone*(0.89+0.87*brightness),light*(0.92+0.12*grain),smoothstep(0.58,0.815,slope))*(1.-forestTint);
        }
        if scene.sun.w==4. {
            let winter=smoothstep(-345.,45.,p.y+grain*94.);
            let pine=0.39*terrain_noise(p.xz*0.0028)+0.26*terrain_noise(p.xz*0.013)+0.2*grain+0.15*terrain_noise(q*0.28);
            let timber=smoothstep(0.28,0.64,pine+0.073);
            let woodsColor=mix(vec3f(0.115,0.201,0.276),vec3f(0.38,0.482,0.55),longgrain)*(.58+brightness);
            let trees=timber*(1.-winter)*(0.48+0.52*smoothstep(-943.,-832.,p.y))*smoothstep(80.,290.,dist);
            c=mix(mix(stone*(0.6+brightness),faceShade*vec3f(0.77,0.83,0.92),cover),woodsColor,trees*0.935);
        }
        if scene.sun.w==5. {
            let sunlit=select(vec3f(1.),vec3f(1.21,0.997,0.794),scene.daylight.z<0.5);
            let firs=(1.-smoothstep(-751.,-568.,p.y+55.*grain))*smoothstep(0.47,0.72,grain+terrain_noise(q*0.13)*0.28);
            let shade=vec3f(0.375,0.535,0.739)+sunlit*brightness*0.85;
            c=mix(stone*(0.48+brightness),shade*(0.91+0.15*grain),smoothstep(0.58,0.79,slope))*(1.-0.51*firs);
            if p.y < -1068. && p.y > -1074. && p.x>2100. && p.z>555. && p.z<1650. && p.x<3620. {
                c=mix(c,vec3f(0.46,0.73,0.84)*(0.91+0.18*grain),smoothstep(0.97,1.,n.y));
            }
        }
        if scene.sun.w==6. {
            let fir=smoothstep(0.36,0.66,grain+0.12*terrain_noise(q*0.25))*(1.-smoothstep(-545.,-345.,p.y+grain*79.));
            let sunSlope=vec3f(0.398,0.538,0.74)+brightness*vec3f(0.934,0.776,0.563);
            let lowland=1.-smoothstep(-1580.,-1090.,p.y);
            let hillside=mix(stone*(0.66+brightness),sunSlope*(0.9+0.171*grain),cover);
            let pine=mix(vec3f(0.079,0.149,0.172),vec3f(0.31,0.398,0.49),grain)*(0.76+brightness);
            c=mix(mix(hillside,pine,fir*0.83),vec3f(0.267,0.353,0.386)*(grain+0.42),lowland);
        }
        if scene.sun.w>=7. {
            var pineLine=-270.;
            var rock=vec3f(0.305,0.32,0.355);
            var ambient=vec3f(0.331,0.481,0.705);
            var direct=vec3f(0.99,0.944,0.826);
            if scene.sun.w==7. {pineLine=-103.;rock=vec3f(0.366,0.283,0.234);}
            if scene.sun.w==8. {pineLine=-146.;ambient=vec3f(0.295,0.359,0.59);direct=vec3f(1.461,0.952,0.612);}
            if scene.sun.w==9. {pineLine=-322.;rock=vec3f(0.46,0.343,0.291);direct=vec3f(1.172,0.877,0.672);}
            if scene.sun.w==10. {pineLine=-311.;ambient=vec3f(0.305,0.457,0.649);}
            if scene.sun.w==11. {pineLine=-205.;}
            let rockFace=rock*(0.62+0.7*brightness)*(0.73+0.38*longgrain+0.29*grain);
            let firs=(1.-smoothstep(pineLine-205.,pineLine+42.,p.y+grain*79.))*smoothstep(0.33,0.705,grain+0.132*terrain_noise(q*0.19));
            let sunFace=(ambient+brightness*direct)*(0.93+0.139*grain);
            let woodland=mix(vec3f(0.057,0.117,0.134),vec3f(0.313,0.411,0.502),grain)*(0.86+brightness*0.78);
            let coverSlope=smoothstep(0.543,0.821,slope+0.084*(longgrain-0.5));
            c=mix(mix(rockFace,sunFace,coverSlope),woodland,firs*0.89);
        }
        if scene.sun.w>0.5 {
            let stratum=textureSample(cliff,linear_s,(p.xz+vec2f(0.53,0.87)*p.y)*0.014).r;
            c*=1.+(stratum-0.41)*(0.71-0.44*n.y);
        }
        if snowBank {
            let weight=smoothstep(1.6,13.,margin)*smoothstep(220.,305.,dist);
            c=mix(distant_snow(i,n),c,weight);
        } else if k==14u {
            c=mix(snow_lighting(n,visibility(p,n),0.,0.),c,smoothstep(45.,125.,dist));
        }
    } else if k==34u {
        c=snow_lighting(n,visibility(p,n),0.,0.)*base;
    } else if k==55u {
        // Lokales Bruchmuster und poröser, durchscheinender Fuß. Deckung
        // und Relief lösen sich bei kleiner Bildschirmgröße zusammen auf.
        let q=(i.col.xy+vec2f(0.32,-0.46)*i.col.z)*82.;
        let detail=1.-smoothstep(4.,15.,dist);
        let crust=crust_relief(q)*detail;
        let speck=(noise(q*1.81)-0.5)*detail;
        let bump=normalize(n+0.29*vec3f(crust.x,0.,crust.y));
        let terrain=terrain_at(uv,scene.piste.z);
        let light=visibility(p,n)*terrain.x;
        let ambient=mix(0.48+0.52*terrain.y,1.,light*0.63);
        let scatter=0.075*pow(saturate(dot(-view,sun)),4.);
        let dust=vec3f(0.157,0.13,0.102)*(1.-0.75*light);
        let face=snow_lighting(bump,light,0.,scatter)*ambient+dust;
        let foot=smoothstep(-0.004,0.014,i.col.z);
        let shade=0.79+0.261*foot+0.19*speck+1.06*crust.z+0.09*i.col.w;
        c=face*shade;
    } else if k==13u {
        let grain=textureSample(wood,linear_s,uv).r;
        c=lit(base*(1.+1.15*(grain-0.5)),n,visibility(p,n));
    } else if k==52u {
        // Leicht durchbrochene, gespannte Fassade des Startportals.
        let weave=sin(uv.x*830.)*cos(uv.y*274.);
        let ripple=0.018*cos(uv.x*37.+uv.y*4.)+0.009*sin(uv.y*83.);
        c=base*(0.9+ripple+0.081*weave+0.048*noise(uv*94.));
    } else if k==53u {
        // Aufdruck auf festen Platten im Startraum (ohne Stoffrand und Schnee).
        let column=floor(uv.y/7.);
        let tile=vec2f((uv.x+column)/4.,uv.y/7.-column);
        let ink=textureSample(banners,linear_s,tile).r;
        if ink<0.37 {discard;}
        c=base*(0.84+0.16*visibility(p,n));
    } else if k==15u || k==17u || k==33u {
        let reflected=env(reflect(-view,n));
        c=mix(base*0.64,reflected,0.235+0.51*rim);
        if base.r>0.6 {c=base*(1.06-rim*0.49)+reflected*0.15;}
        c+=0.57*pow(spec,73.);
    } else if k==45u {
        // Das dünne Gewebe lässt auch auf der Schattenseite Licht durch.
        let silk=0.72+0.44*dot(n,sun)+0.13*n.y;
        c=base*silk+0.077*rim;
    } else if k==16u {
        let tri=cross(dpdx(p),dpdy(p));
        let facet=tri*sign(dot(tri,n))*inverseSqrt(max(1.e-24,dot(tri,tri)));
        n=normalize(mix(n,facet,0.31));
        let w=pow(abs(n),vec3f(4.));
        let blend=w/max(w.x+w.y+w.z,0.01);
        let q=p*0.264;
        let diffuse=textureSample(cliff,linear_s,q.zy).rgb*blend.x+
            textureSample(cliff,linear_s,q.xz).rgb*blend.y+textureSample(cliff,linear_s,q.xy).rgb*blend.z;
        let dx=textureSample(cliff_n,linear_s,q.zy).rg*2.-1.;
        let dy=textureSample(cliff_n,linear_s,q.xz).rg*2.-1.;
        let dz=textureSample(cliff_n,linear_s,q.xy).rg*2.-1.;
        let perturbed=normalize(n+0.68*(vec3f(0.,dx.y,dx.x)*blend.x+vec3f(dy.x,0.,dy.y)*blend.y+vec3f(dz,0.)*blend.z));
        let sh=visibility(p,n);
        let g=lumin(diffuse);
        let fleck=textureSample(cliff,linear_s,p.xy*0.83).g;
        let striation=textureSample(cliff,linear_s,(p.xz+vec2f(0.24,2.1)*p.y)*0.091).g;
        let band=uv.x+0.054*striation+0.027*fleck;
        let fracture=abs(fract(band*2.65)-0.5);
        let seam=(1.-smoothstep(0.001,0.052+fwidth(band),fracture))*(1.-smoothstep(0.017,0.15,fwidth(band)));
        let granite=base*(g*2.25+0.09)*(0.46+0.98*fleck+0.98*striation)*vec3f(0.966,0.978,1.)*
          (1.-0.48*seam+0.136*sin(band*12.7));
        let coverage=0.58*n.y+0.42*perturbed.y+0.34*(noise(p.xz*2.2)-0.5)+0.61*(g-0.31)+0.39*(fleck-0.34)+0.73*(striation-0.29);
        let ice=smoothstep(0.32,0.559,coverage+0.18*uv.y-0.09*seam);
        c=mix(lit(granite,perturbed,sh),snow_lighting(normalize(n+vec3f(0.,0.36,0.)),sh,0.,0.)*(0.86+0.39*striation),ice)*(1.-0.60*uv.y);
    } else {
        let rider=terrain_at(scene.piste.xy,scene.piste.z);
        let inRace=select(0.,1.-smoothstep(8.,23.,dist),k>=20u && k<=31u && scene.lens.y==0.);
        let vis=visibility(p,n)*mix(1.,rider.x,inRace);
        base*=1.-0.31*inRace*(1.-rider.y);
        let gloss=saturate(i.col.a);
        let reflection=reflect(-view,n);
        c=lit(base,n,vis);
        if k==24u {
            let layer=textureSampleLevel(cloud_field,cloud_sampler,cloud_uv(p,reflection),1.).r;
            let bank=cloud_opacity(layer)*(1.-scene.daylight.y);
            let reflectedSky=mix(cloud_color(reflection)*vec3f(0.84,0.96,1.12),vec3f(0.85,0.891,0.946),bank);
            let landscape=mix(env(reflection),reflectedSky,smoothstep(0.11,0.35,reflection.y));
            let iridescence=0.5+0.5*cos(8.*dot(view,n)+vec3f(0.,2.05,4.1));
            let top=select(base*0.86,vec3f(1.,0.375,0.075),gloss>0.8);
            let low=select(base*0.22+vec3f(0.025,0.055,0.18),vec3f(0.048,0.656,1.07),gloss>0.8);
            let coating=mix(top,low,smoothstep(-0.56,0.65,reflection.y));
            c=landscape*coating*1.21+select(base*0.095,vec3f(0.097,0.058,0.046),gloss>0.8);
            c=mix(c*(0.88+iridescence*0.33),landscape,0.54*rim);
            c+=(pow(spec,165.)+0.098*pow(spec,29.))*vis;
        }else if k==23u || k==25u || (k>=27u && k<=29u) {
            let coating=select(0.14,0.52,k==25u);
            c=mix(c,env(reflection),coating+0.33*rim);
            c+=pow(spec,127.)*1.27*vis;
            let gleam=pow(saturate(0.89+0.11*reflection.y),11.);
            c+=vec3f(0.071,0.093,0.119)*gleam*(1.-0.67*rim);
        }else if k==31u {
            // Lokale Nähte am gefütterten Rennhandschuh. Die Steppstiche
            // laufen entlang der Teile und verschwinden unter Pixelgröße.
            let leather=textureSample(cliff_n,linear_s,uv*11.).xy-0.5;
            let mm=uv*1000.;
            let resolution=length(fwidth(mm));
            let offset=select(0.,0.5,mm.y>0.);
            let dash=1.-smoothstep(0.29,0.48,abs(fract(mm.x*0.235+offset)-0.5));
            let thread=(1.-smoothstep(0.18,0.53,abs(abs(mm.y)-2.)))*dash;
            let close=1.-smoothstep(0.58,2.18,resolution);
            let seam=1.-smoothstep(0.16,1.19,abs(mm.y));
            let glint=pow(saturate(spec+leather.x*0.19),27.);
            let grain=0.17*leather.y+0.084*(noise(mm*1.04)-0.5)*close;
            let pale=smoothstep(0.43,0.78,min(min(base.r,base.g),base.b));
            c*=1.06+grain-0.34*seam-0.16*pale;
            c+=vec3f(0.055,0.068,0.082)*(rim+leather.x*0.28);
            c+=vec3f(0.22,0.224,0.245)*(thread*close+glint*vis*gloss*2.);
        }else if k==21u || k==26u || k==22u {
            // Kaschierter Stoff mit Köperbindung, Falten und streifendem
            // Glanz. Einzelne Fäden nur rendern, solange sie auflösbar sind.
            let fold=textureSample(snow,linear_s,uv*vec2f(0.7,1.5)).rg*2.-1.;
            let wrinkle=textureSample(corduroy,linear_s,uv.yx*0.78);
            let cloth=uv*vec2f(464.,525.);
            let threads=sin(cloth.x+cloth.y)*sin(2.17*cloth.y-cloth.x);
            let weave=threads*(1.-smoothstep(0.57,2.77,length(fwidth(cloth))));
            let lambert=dot(n,sun);
            let creases=0.09*fold.r+0.081*fold.g+0.20*(wrinkle.b-0.93);
            let fiber=1.+0.051*weave+creases+0.068*(wrinkle.a-0.5);
            let hair=pow(1.-saturate(dot(view,n)),3.)*(0.37+0.63*vis);
            let satin=pow(saturate(spec+0.07*creases),24.+gloss*34.);
            c*=fiber;
            c+=vec3f(0.203,0.197,0.18)*hair+vec3f(0.017,0.028,0.044)*max(0.,n.y+0.2);
            c+=vec3f(0.94,0.96,1.)*satin*vis*(0.053+gloss*0.19);
            c+=vec3f(0.1,0.094,0.082)*vis*rim*saturate(lambert+0.5);
        }else{
            if k==20u && base.r>base.g*1.1 && base.g>base.b*1.22{
                let grain=textureSample(wood,linear_s,uv*vec2f(0.89,1.81)).r;
                c*=1.+0.54*(grain-0.5);
            }
            c+=vec3f(pow(spec,21.+gloss*150.)*gloss*vis*0.77);
            c+=rim*(0.051+gloss*0.14)*vec3f(0.88,0.92,1.);
            c+=max(0.,n.y)*gloss*gloss*vec3f(0.14,0.16,0.22);
        }
    }
    if scene.daylight.y>0.5 {
        let alps = k==14u || k==36u;
        let road = k==1u || k==5u || k==6u || k==55u;
        let racer = (k>=20u && k<=31u) || k==7u || k==13u || k==15u;
        let mist=vec3f(0.239,0.306,0.479);
        if k==39u {return vec4f(base*(1.09+0.22*abs(dot(n,view))),depth);}
        if k==40u {
            let frame=abs(uv-0.5);
            let edge=smoothstep(0.19,0.5,max(frame.x,frame.y));
            let bars=smoothstep(0.017,0.046,min(frame.x,abs(uv.y-0.66)));
            let glass=(1.-0.27*edge)*(0.31+0.69*bars);
            let tint=mix(glass,0.85,smoothstep(60.,159.,dist));
            return vec4f(base*tint*(1.46-0.59*smoothstep(115.,780.,dist)),depth);
        }
        if k==41u {return vec4f(base,depth);}
        if alps {
            let ridge=0.48+0.52*max(dot(n,normalize(vec3f(0.53,0.74,0.26))),0.);
            if scene.daylight.w>0.5 {
                let foggy=1.-exp(-dist*0.000125);
                let shade=(c*vec3f(0.115,0.142,0.24)+vec3f(0.009,0.012,0.024))*ridge;
                return vec4f(mix(shade,vec3f(0.041,0.053,0.093),foggy),depth);
            }
            let shade=(c*vec3f(0.254,0.33,0.535)+vec3f(0.004,0.013,0.031))*ridge;
            return vec4f(mix(shade,mist,0.83*(1.-exp(-dist*0.000161))),depth);
        }
        var lux=0.;
        var reflection=0.;
        if dist<285. {
            for(var j=0u;j<12u;j++){
                let source=scene.lamps[j];
                let delta=source.xyz-p;
                let d2=dot(delta,delta);
                if d2<3969. && source.w>0. {
                    let dir=delta*inverseSqrt(max(0.01,d2));
                    let weight=source.w*(1.-smoothstep(620.,3969.,d2))/(1.+0.0025*d2);
                    lux+=weight*(0.43+0.77*max(dot(n,dir),0.));
                    if road || k==24u {
                        reflection+=weight*pow(saturate(dot(normalize(dir+view),n)),36.);
                    }
                }
            }
        }
        // Breite Lichtleiste im Startraum. Kurze Reichweite, damit der
        // erste Streckenabschnitt unter seinem eigenen Flutlicht bleibt.
        if scene.lamps[0].w<0. {
            let delta=scene.lamps[0].xyz-p;
            let d2=dot(delta,delta);
            let incidence=max(0.,dot(n,delta)*inverseSqrt(max(0.01,d2)));
            lux+=(0.91+0.42*incidence)*(1.-smoothstep(4.,38.,d2));
        }
        let baseNight=select(vec3f(0.228,0.304,0.517),vec3f(0.44,0.528,0.693),road);
        let lightLevel=select(0.88,0.62,road);
        var factor=baseNight+vec3f(0.79,0.82,0.81)*lightLevel*min(1.15,lux);
        if scene.daylight.w>0.5 {
            // Kaltes Flutlicht hält Schnee, Tore und Fahrspur gut lesbar.
            factor=select(vec3f(0.16,0.22,0.37),vec3f(0.44,0.49,0.58),road)
                +vec3f(0.81,0.83,0.85)*lightLevel*min(1.2,lux);
        }
        if racer {factor=max(factor,vec3f(0.854,0.886,0.978));}
        if k==9u || k==4u || k==18u || k==37u || k==52u || k==53u {factor=max(factor,vec3f(0.82,0.89,1.04));}
        if k==50u {factor=vec3f(1.);}
        if k==8u {factor=vec3f(0.91,0.94,1.);}
        if k==47u && c.r>0.87 && c.r>c.g*1.21 {factor=vec3f(0.94,0.895,0.811);}
        c=c*factor+reflection*vec3f(0.115,0.145,0.155);
        if k==42u {
            let bounce=max(dot(n,normalize(vec3f(0.46,0.78,0.31))),0.);
            let stucco=noise((p.xz+vec2f(0.,p.y))*2.5);
            let warm=vec3f(0.21,0.103,0.042)*lux;
            c=base*(vec3f(0.225,0.255,0.382)*(0.69+bounce*0.77+stucco*0.18)+warm);
        }
        if k==1u && scene.slalom_guide.y>0. {c=slalom_line(c,i);}
        let fog=select(1.-exp(-dist*0.00155),0.74*(1.-exp(-dist*0.00016)),k==42u || k==44u || k==45u || (k>=47u && k<=49u));
        var lit=mix(c,select(mist,vec3f(0.046,0.059,0.107),scene.daylight.w>0.5),fog);
        if scene.daylight.w>0.5 && dist<285. {
            // Weiche Lichtkegel im Schneestaub entlang des Sichtstrahls.
            let ray=normalize(p-scene.eye.xyz);
            var beams=0.;
            for(var j=0u;j<12u;j++) {
                let lamp=scene.lamps[j];
                let along=clamp(dot(lamp.xyz-scene.eye.xyz,ray),0.,dist);
                let sample=scene.eye.xyz+ray*along;
                let below=lamp.y-sample.y;
                let width=2.+max(0.,below)*0.34;
                let radial=length(sample.xz-lamp.xz);
                let cone=exp(-radial*radial/(width*width));
                beams+=cone*smoothstep(0.,3.,below)*(1.-smoothstep(12.,38.,below))
                    *saturate(lamp.w)*(1.-exp(-dist*0.024));
            }
            lit+=vec3f(0.075,0.103,0.15)*min(1.1,beams);
        }
        return vec4f(lit,depth);
    }
    if k==1u && scene.slalom_guide.y>0. {c=slalom_line(c,i);}
    let atmo=1.-exp(-dist*0.00155);
    let valley=smoothstep(186.,1050.,dist);
    let facingSun=dot(-view,sun);
    var glow=0.;
    if facingSun>0.42 {
        glow=pow(facingSun,9.)*sun_patch(scene.eye.xyz);
    }
    let air=select(vec3f(0.806,0.877,0.935),vec3f(0.827,0.825,0.883),(scene.sun.w==2. && scene.daylight.z<0.5 || scene.sun.w==3. && scene.daylight.z<0.5))+glow*vec3f(0.15,0.08,0.027);
    if scene.sun.w>0.5 {
        let far=1.-exp(-dist*select(0.000097,0.000042,scene.sun.w>=6.));
        let haze=0.22*(1.-exp(-dist*0.0045))+0.77*far;
        // Durchgehende Sicht ins Tal: Schnee und Gelände teilen den Dunst.
        c=mix(c,air,haze);
        if scene.sun.w==4. {
            let valleyMist=exp(-0.000024*(p.y+799.)*(p.y+799.));
            let hazeBand=0.23*valleyMist*smoothstep(215.,1150.,dist);
            c=mix(c,vec3f(0.862,0.924,0.984),hazeBand);
        }
    } else if k==14u || k==36u || k==44u || (k>=47u && k<=49u) {
        // Im Tal hängt etwas mehr Dunst. Auch nach mehreren Kilometern
        // sollen die bewaldeten Flanken noch vom Schnee zu trennen sein.
        let band=exp(-abs(p.y+784.)*0.006);
        let haze=1.-exp(-dist*(0.000087+band*0.000059));
        let blueAir=mix(vec3f(0.312,0.425,0.565),vec3f(0.446,0.568,0.70),smoothstep(1000.,12200.,dist));
        c=mix(c,blueAir+glow*vec3f(0.12,0.09,0.055),haze);
        c=mix(c,vec3f(0.692,0.766,0.858),band*0.16*smoothstep(500.,1810.,dist));
    } else if k==2u || k==12u {
        // Die Kronen gehen in die Waldtextur über.
        c=mix(c,vec3f(0.35,0.451,0.538),0.79*max(atmo,valley));
    } else {
        let veil=mix(vec3f(0.522,0.653,0.818),air,valley);
        c=mix(c,veil,max(atmo,valley*0.78));
    }
    c+=glow*vec3f(0.16,0.098,0.053)*(0.34+0.66*smoothstep(0.,44.,dist));
    if scene.daylight.z>0.5 {
        let overcast=saturate(scene.weather.w*0.65+scene.weather.z*0.57);
        let grey=dot(c,vec3f(0.21,0.72,0.07));
        c=mix(c,vec3f(grey)*vec3f(0.89,0.96,1.04),overcast*0.255);
        c=mix(c,c*vec3f(1.053,1.024,0.99),scene.daylight.x);
        let density=scene.weather.z*(0.0065+scene.weather.z*0.0105);
        let band=0.87+0.16*noise(p.xz*0.014+vec2f(p.y*0.023,0.));
        let depthFog=max(0.,dist-6.);
        let cloud=1.-exp(-density*depthFog*band*(0.65+0.006*depthFog));
        c=mix(c,vec3f(0.773,0.839,0.902),cloud);
    }
    return vec4f(c,depth);
}
struct Sky { @builtin(position) clip: vec4f, @location(0) ray: vec3f }
@vertex fn sky_v(@builtin(vertex_index) ix:u32)->Sky{
    let pt=vec2f(f32((ix<<1u)&2u),f32(ix&2u))*2.-1.;
    let clip=vec4f(pt,0.,1.);
    return Sky(clip,(scene.inv*clip).xyz);
}
@fragment fn sky_f(i:Sky)->@location(0) vec4f{
    return vec4f(sky_color(normalize(i.ray)),1.);
}
