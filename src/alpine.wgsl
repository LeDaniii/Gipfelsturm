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
    daylight: vec4f, // Sonne, Flutlicht, gewähltes Wetter
    slalom_guide: vec4f, // Rennmeter, nächstes Tor, Tormitte, halbe Breite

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
}
fn world(v: Vtx, light:bool) -> vec3f {
    if v.kind>=32. && v.kind<=34. {
        let u=(fract(abs(v.uv.x)+scene.eye.w*sign(v.uv.x)*0.022)-0.5)*192.;
        let t=fract(u/64.+0.5);
        let y=0.038*u-7.6*t*(1.-t);
        return v.pos+vec3f(cos(v.uv.y)*u,y,-sin(v.uv.y)*u);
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
    if v.kind==37. {
        let q=v.uv.x;
        let wind=scene.eye.w*3.1-v.pos.x*0.28-v.pos.z*0.27-q*9.;
        return v.pos+q*vec3f(0.06*cos(wind),0.076*sin(wind*0.91)-q*0.088,0.18*sin(wind));
    }
    if v.kind==4. {
        return v.pos+vec3f(0.,0.,sin(3.14159*v.uv.x)*0.053*sin(v.uv.x*9.+v.pos.x+scene.eye.w*3.7));
    }
    if v.kind==2. {
        var toEye=scene.eye.xyz-v.pos;
        if light {toEye=scene.sun.xyz;}
        let across=normalize(vec3f(toEye.z,0.,-toEye.x));
        return v.pos+across*(fract(v.uv.x*4.)-0.5)*v.n.x+vec3f(0.,(1.-v.uv.y)*v.n.y,0.);
    }
    return v.pos;
}
@vertex fn vertex(v:Vtx)->Pixel{
    let p=world(v,false);
    return Pixel(scene.vp*vec4f(p-scene.eye.xyz,1.),p,v.n,v.col,v.uv,u32(v.kind));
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
    if i.kind==2u && textureSampleLevel(forest,linear_s,i.uv,2.).a<0.33 {discard;}
    if i.kind==12u && textureSampleLevel(branches,linear_s,i.uv,1.).a<0.39 {discard;}
    if i.kind==3u || i.kind==5u || i.kind==6u || i.kind==7u || i.kind==8u {discard;}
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
    if c<1. && falloff(far)>0. {
        value=mix(1.,read_shadow(shadows,far,0.000115),falloff(far));
    }
    if c>0. {
        value=mix(value,read_shadow(close_shadows,near,0.00009),c);
    }
    return value;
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
@fragment fn mist_f(i:Pixel)->@location(0) vec4f{
    let q=i.uv*2.-1.;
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
fn sky_color(d:vec3f)->vec3f{
    let u=0.513+0.431*sin(atan2(d.x,-d.z));
    let v=0.388-asin(clamp(d.y,-0.98,0.98))*1.12;
    let uv=vec2f(clamp(u,0.002,0.998),clamp(v,0.003,0.67));
    let bg=textureSampleLevel(panorama,linear_s,uv,0.).rgb;
    // Das Gletschermassiv bleibt in der Ferne, die Wolken bewegen sich am Himmel.
    let cu=atan2(d.x,-d.z)*0.15915+0.265+0.00042*scene.eye.w;
    let cv=0.449-max(d.y,0.)*0.52;
    let cloud=textureSampleLevel(clouds,linear_s,vec2f(cu,clamp(cv,0.02,0.465)),0.).rgb;
    let cold=vec3f(0.098,0.316,0.59);
    let atmospheric=vec3f(0.806,0.877,0.935);
    let horizon=pow(saturate(1.-1.49*max(0.,d.y)),2.55);
    let mist=vec3f(0.954,0.936,0.91);
    let blue=bg.b-bg.r;
    let sky=smoothstep(0.084,0.203,blue)*(1.-smoothstep(0.22,0.465,v));
    let depth=0.23+0.37*smoothstep(0.22,0.52,v);
    let mountain=mix(bg*vec3f(1.075,1.058,1.02),vec3f(0.65,0.767,0.869),depth);
    let soft=mix(cold,vec3f(0.903,0.925,0.939),smoothstep(0.32,0.88,cloud.r));
    let nonblue=mix(soft,atmospheric,0.51*horizon);
    var c=mix(mountain,nonblue,max(sky,1.-smoothstep(0.112,0.215,v)));
    c=mix(c,atmospheric,smoothstep(0.402,0.558,v));
    if scene.sun.w>0.5 {c=mix(nonblue,atmospheric,1.-smoothstep(-0.035,0.154,d.y));}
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
        if scene.sun.w==15. && d.y>0. {
            // Zwei leicht gegeneinander versetzte Polarlichtvorhänge über Levi.
            let t=scene.eye.w*0.085;
            let arc=d.z*2.7 + d.x*2.1 + 0.21*sin(t+d.x*5.);
            let ripple=0.034*sin(arc*4.1+t)+0.018*cos(arc*8.6-t);
            let floorY=0.18+0.077*sin(arc*1.6+t)+ripple;
            let curtain=d.y-floorY;
            let fold=arc+0.24*d.y;
            let ray=0.55+0.28*noise(vec2f(fold*68.,t))+0.17*sin(fold*134.-t);
            let glowEdge=smoothstep(-0.027,0.015,curtain)*exp(-max(0.,curtain)*8.);
            let upper=smoothstep(0.055,0.15,curtain)*exp(-max(0.,curtain-0.15)*6.5);
            let veil=smoothstep(0.04,0.14,d.y)*(1.-smoothstep(0.43,0.78,d.y));
            let green=vec3f(0.032,0.48,0.321)*glowEdge;
            let violet=vec3f(0.167,0.095,0.327)*upper;
            night+=(green+violet)*ray*veil*(1.-0.87*scene.weather.z);
        }
        let stars=d.xz/(1.03+d.y)*401.;
        let speck=1.-smoothstep(0.018,0.235,length(fract(stars)-0.5));
        let star=smoothstep(0.985,1.,hash(floor(stars)))*speck*smoothstep(0.10,0.49,d.y);
        let moon=length(d-normalize(vec3f(-0.74,0.361,-0.678)));
        let glow=vec3f(0.7,0.88,1.)*(exp(-moon*19.)*0.32+0.97*(1.-smoothstep(0.022,0.023,moon)));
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
    let sun=pow(radius,8.)*0.18+pow(radius,48.)*0.32+pow(radius,540.)*0.32;
    c=mix(c,mist,sun);
    c+=vec3f(0.27,0.118,0.018)*sun;
    let azure=mix(vec3f(0.036,0.269,0.608),vec3f(0.768,0.89,0.997),horizon);
    c=mix(c,azure+min(1.0,sun)*vec3f(1.05,0.89,0.57),scene.daylight.x*0.86);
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
fn snow_lighting(n:vec3f, vis:f32, hot:f32, scatter:f32)->vec3f{
    let diffuse=max(0.,dot(n,scene.sun.xyz));
    let rebound=vec3f(0.185,0.280,0.443)+vec3f(0.067,0.074,0.09)*max(n.y,0.);
    let light=select(vec3f(1.36,1.087,0.755),vec3f(1.68,1.055,0.59),(scene.sun.w==2. && scene.daylight.z<0.5 || scene.sun.w==3. && scene.daylight.z<0.5));
    return gamma(rebound*(0.88+0.12*n.y)+vis*light*(0.082+0.975*diffuse+hot+scatter));
}
fn lit(base:vec3f,n:vec3f,vis:f32)->vec3f{
    let diffuse=max(0.,dot(n,scene.sun.xyz));
    let sky=vec3f(0.329,0.395,0.488)+vec3f(0.172,0.182,0.204)*n.y;
    let bounce=vec3f(0.213,0.208,0.22)*max(0.,-n.y)+vec3f(0.14,0.112,0.089)*max(0.,n.z);
    let sun=vec3f(1.29,1.027,0.794);
    return gamma(lin(base)*(sky+bounce+sun*(diffuse+0.026)*vis));
}

@fragment fn fragment(i:Pixel)->@location(0) vec4f{
    let p=i.p;
    let to_eye=scene.eye.xyz-p;
    let dist=length(to_eye);
    let view=to_eye/dist;
    let sun=scene.sun.xyz;
    let h=normalize(sun+view);
    let uv=i.uv;
    var n=normalize(i.n);
    var base=i.col.rgb;
    let k=i.kind;
    let depth=saturate(log2(1.+dist)/9.);
    if k==43u || (scene.daylight.y<0.5 && (k==42u || k==40u || k==39u)) {
        if scene.daylight.y>0.5 {
            return vec4f(mix(base*vec3f(0.145,0.193,0.294),vec3f(0.22,0.268,0.399),1.-exp(-dist*0.00042)),depth);
        }
        if k==40u {base=vec3f(0.1,0.19,0.31);}
        if k==39u {base=min(base,vec3f(0.68));}
        let light=0.43+0.42*max(0.,dot(n,sun));
        let color=base*vec3f(0.86,0.93,1.)*light;
        let haze=0.16+0.82*(1.-exp(-dist*0.00036));
        return vec4f(mix(color,vec3f(0.765,0.842,0.943),max(haze,1.-exp(-dist*scene.weather.z*0.013))),depth);
    }
    if k>=27u && k<=29u {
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
    }
    var c=base;
    let f=saturate(dot(n,view));
    let rim=pow(1.-f,4.);
    let spec=saturate(dot(h,n));
    if k==37u && scene.sun.w>=7. {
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
        } else if scene.sun.w==16. || scene.sun.w==17. {
            let q=abs(uv-vec2f(0.5))*vec2f(1.59,1.);
            c=select(red,white,min(q.x,q.y)<0.091 && max(q.x,q.y)<0.32);
        } else if scene.sun.w==11. || scene.sun.w==12. || scene.sun.w==13. || scene.sun.w==18. {
            c=select(red,white,abs(uv.y-0.5)<1./6.);
        } else {
            let left=select(blue,vec3f(0.003,0.297,0.157),scene.sun.w==9. || scene.sun.w==14.);
            c=select(select(left,white,uv.x>1./3.),red,uv.x>2./3.);
        }
        c*=0.86+0.12*cos(uv.x*9.-scene.eye.w*3.1+p.x*0.28+p.z*0.27);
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
        let strip=diff*126.+0.7*wind.r;
        let fade=1.-smoothstep(0.57,3.8,fwidth(strip));
        let groom=sin(strip)*fade*(1.-edge)*smoothstep(0.1,0.6,sheet);
        let dn=grain*(0.14+edge*0.57)+wind*0.265+marks*0.17+micro*0.16+vec2f(groom*0.028,0.);
        let normal=normalize(n+vec3f(dn.x,0.,dn.y));
        let light=visibility(p,n);
        let crystal=hash(floor(p.xz*247.));
        let gleam=pow(saturate(dot(h,normal)),73.);
        let distant=pow(saturate(dot(h,n)),19.);
        let highlights=0.067*gleam+0.058*distant;
        let scatter=0.035*pow(max(0.,dot(-view,sun)),4.);
        let dye=smoothstep(0.038,0.174,abs(x-width+1.27+0.082*wind.x+0.20*grain.y));
        let blueLine=1.-dye;
        let tint=mix(vec3f(1.),vec3f(0.203,0.53,0.82),blueLine*(0.64+0.38*micro.x));
        let ao=contact(p)*(1.-0.089*edge-0.09*abs(n.x));
        let sheen=snow_lighting(normal,light,highlights,scatter);
        let ice_area=i.col.g*(1.-scene.weather.y)*(1.-0.68*scene.daylight.x);
        let glazing=mix(ice_area,1.,scene.weather.x);
        let ice=glazing*(1.-edge)*mix(smoothstep(0.13,0.67,sheet+0.14*wind.x),0.92,0.68*scene.weather.x);
        let polished=mix(sheen*vec3f(0.68,0.84,0.968),env(reflect(-view,normal)),0.23)+gleam*0.26;
        c=mix(sheen,polished,ice*0.86)*tint*ao;
        let glaze=scene.weather.x*(1.-edge);
        c=mix(c,c*vec3f(0.65,0.84,1.08)+vec3f(0.11,0.14,0.19)*(1.-f)*sheet,glaze);
        let reflec=pow(max(0.,dot(reflect(-view,normal),sun)),56.);
        c+=glaze*(0.39*reflec+0.051*sheet)*vec3f(0.76,0.93,1.);
        let fromLine=abs(uv.x-i.col.r+wind.r*0.14);
        let packed=1.-smoothstep(1.34,4.35,fromLine);
        let rut=smoothstep(1.47,1.76,fromLine)*(1.-smoothstep(1.76,2.1,fromLine));
        let crust=mix(vec3f(1.02,1.028,1.045)+vec3f(0.07*wind.x),vec3f(0.675,0.821,0.94),packed);
        c*=mix(vec3f(1.),crust-vec3f(0.065*rut),scene.weather.y*(1.-edge));
        let pale=sin(diff*2.35)+0.5*sin(5.1*diff+1.13);
        c*=0.969+0.038*(sheet-0.5)-0.008*pale-0.007*groom;
        // Gebündelte Kufenrillen, getrennt von den parallelen Walzenlinien.
        for(var lane=0;lane<2;lane++){
            let j=f32(lane);
            let track=uv.x+1.31*sin(s*(0.058+0.017*j)+1.2*j)+0.34*cos(s*0.157+2.9*j)+j*3.11;
            let unit=3.63+1.84*j;
            let grooves=abs(fract(track/unit)-0.50)*unit-0.19;
            let aa=fwidth(grooves);
            let edge1=1.-smoothstep(0.,0.032+aa,abs(grooves));
            let edge2=1.-smoothstep(0.,0.042+aa,abs(grooves+0.028));
            c*=1.-(edge1*0.145-edge2*0.084)*(1.-edge)*(1.-smoothstep(0.016,0.11,aa))*(0.75+0.25*sin(0.31*s+uv.x));
        }
        let powder=crystal-0.5;
        let glint=smoothstep(0.975,1.,crystal)*max(0.,sin(dot(view,vec3f(52.,124.,20.))))*0.18;
        c+=(powder*0.043+glint*light)*(1.-smoothstep(6.,24.,dist));
        // Fest im Schnee verankerte Schleifspuren und kleine Harschflächen
        // geben dem Auge auf breiten, gleichmäßig hellen Hängen Maßstab.
        if dist<34. {
            let near=(1.-smoothstep(9.,34.,dist))*(1.-edge);
            let scuff=noise(vec2f(uv.x*2.7+0.38*s,s*1.85)+wind*0.19);
            let cut=smoothstep(0.58,0.96,scuff)*(0.55+0.45*abs(marks.r));
            let rib=sin(uv.x*16.+0.7*s+3.1*wind.r)*0.014;
            c*=1.+near*(rib+0.049*marks.g-0.137*cut);
        }
    } else if k==2u || k==12u {
        var b:vec4f;
        if k==2u {b=textureSample(forest,linear_s,uv);}else{b=textureSample(branches,linear_s,uv);}
        if b.a<mix(0.34,0.24,smoothstep(52.,145.,dist)){discard;}
        let texel=b.rgb/max(0.73,b.a);
        c=texel*base;
        if k==2u{
            c*=vec3f(1.033,1.,0.977)*(0.61+0.47*smoothstep(0.,0.83,1.-uv.y));
        }else{
            let sh=visibility(p,vec3f(0.,1.,0.));
            c*=mix(vec3f(0.555,0.66,0.812),vec3f(1.255,1.15,1.044),sh);
        }
        c+=vec3f(0.013,0.022,0.036);
    } else if k==3u {
        let net=uv+vec2f(0.14*sin(0.39*uv.x)+0.31*uv.y,0.13*sin(uv.x*0.36));
        let q=abs(fract(net)-0.5);
        let width=0.043+min(0.135,dist*0.00214);
        if min(q.x,q.y)>width {discard;}
        c=mix(base,vec3f(0.87,0.737,0.66),smoothstep(10.,55.,dist)*0.54);
        c*=0.63+0.34*visibility(p,vec3f(0.,1.,0.));
    } else if k==4u || k==9u {
        let q=uv*2.-1.;
        if k==4u {
            let peaks=min(abs(abs(q.x+0.23)*1.57-0.38-q.y),abs(abs(q.x-0.20)*1.57-0.53-q.y));
            if peaks<0.135 && q.y<0.37 && abs(q.x)<0.74 {c=vec3f(1.);}
            c*=0.946+0.039*sin(q.x*4.)+0.039*cos(q.x*9.+scene.eye.w*3.7);
            if abs(q.y)>0.88 {c*=0.74;}
        } else {
            let column=floor(uv.y/7.);
            let tile=vec2f((uv.x+column)/5.,uv.y/7.-column);
            let ink=textureSample(banners,linear_s,tile).a;
            c=mix(c,vec3f(0.985),ink);
            c*=0.889+0.039*sin(p.x*3.+p.z*3.)+0.026*sin(p.z*20.);
        }
        c*=0.78+0.22*visibility(p,vec3f(0.,1.,0.));
    } else if k==19u {
        // Geschirmte LED-Leuchten an der Startschranke.
        let d=length(uv*2.-1.);
        if d>1. { discard; }
        let led=0.93+0.07*sin(uv.y*96.)*sin(uv.x*96.);
        c=base*(1.9-0.8*d)*led+vec3f(0.19)*(1.-d);
    } else if k==18u {
        let q=uv*2.-1.;
        let x=q.x+0.38*abs(q.y)-0.165;
        let edge=min(abs(x-0.435),abs(x+0.435));
        let stripe=(1.-smoothstep(0.115,0.145,edge))*(1.-smoothstep(0.76,0.8,abs(q.y)));
        let rim=smoothstep(0.925,0.96,max(abs(q.x),abs(q.y)));
        c=mix(c,vec3f(0.96),max(stripe,rim))*(0.78+0.22*visibility(p,n));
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
    } else if k==36u || (k==14u && scene.sun.w>0.5) {
        let q=p.xz+vec2f(0.73,-0.52)*p.y;
        let grain=noise(q*0.08)*0.46+noise(q*0.019)*0.54;
        let longgrain=noise(vec2f(q.x*0.051,p.y*0.16));
        let high=smoothstep(-680.,-205.,p.y);
        let slope=n.y+0.32*(grain-0.52)+0.13*(longgrain-0.5);
        let cover=smoothstep(0.61,0.78,slope);
        let stone=vec3f(0.21,0.259,0.322)*(0.65+0.81*grain);
        let brightness=max(0.,dot(n,sun));
        let faceShade=vec3f(0.486,0.615,0.76)+brightness*vec3f(0.73,0.61,0.452);
        let woods=(1.-high)*smoothstep(0.48,0.76,grain+noise(q*0.39)*0.22)*smoothstep(116.,250.,dist);
        c=mix(stone,faceShade*(0.952+0.083*grain),cover)*(1.-0.51*woods);
        if (scene.sun.w==2. && scene.daylight.z<0.5 || scene.sun.w==3. && scene.daylight.z<0.5) {
            let strata=noise(vec2f(q.x*0.009,p.y*0.092+q.x*0.003));
            let limestone=vec3f(0.265,0.221,0.237)*(0.71+0.52*strata+0.46*grain);
            let light=vec3f(0.47,0.56,0.72)+vec3f(0.996,0.587,0.355)*brightness;
            let forestTint=vec3f(0.56,0.58,0.6)*(1.-high)*smoothstep(0.35,0.70,grain+noise(q*0.45)*0.29)*smoothstep(136.,275.,dist);
            c=mix(limestone*(0.89+0.87*brightness),light*(0.92+0.12*grain),smoothstep(0.58,0.815,slope))*(1.-forestTint);
        }
        if scene.sun.w==4. {
            let winter=smoothstep(-345.,45.,p.y+grain*94.);
            let pine=0.39*noise(p.xz*0.0028)+0.26*noise(p.xz*0.013)+0.2*grain+0.15*noise(q*0.28);
            let timber=smoothstep(0.28,0.64,pine+0.073);
            let woodsColor=mix(vec3f(0.115,0.201,0.276),vec3f(0.38,0.482,0.55),longgrain)*(.58+brightness);
            let trees=timber*(1.-winter)*(0.48+0.52*smoothstep(-943.,-832.,p.y))*smoothstep(80.,290.,dist);
            c=mix(mix(stone*(0.6+brightness),faceShade*vec3f(0.77,0.83,0.92),cover),woodsColor,trees*0.935);
        }
        if scene.sun.w==5. {
            let sunlit=select(vec3f(1.),vec3f(1.21,0.997,0.794),scene.daylight.z<0.5);
            let firs=(1.-smoothstep(-751.,-568.,p.y+55.*grain))*smoothstep(0.47,0.72,grain+noise(q*0.13)*0.28);
            let shade=vec3f(0.375,0.535,0.739)+sunlit*brightness*0.85;
            c=mix(stone*(0.48+brightness),shade*(0.91+0.15*grain),smoothstep(0.58,0.79,slope))*(1.-0.51*firs);
            if p.y < -1068. && p.y > -1074. && p.x>2100. && p.z>555. && p.z<1650. && p.x<3620. {
                c=mix(c,vec3f(0.46,0.73,0.84)*(0.91+0.18*grain),smoothstep(0.97,1.,n.y));
            }
        }
        if scene.sun.w==6. {
            let fir=smoothstep(0.36,0.66,grain+0.12*noise(q*0.25))*(1.-smoothstep(-545.,-345.,p.y+grain*79.));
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
            let firs=(1.-smoothstep(pineLine-205.,pineLine+42.,p.y+grain*79.))*smoothstep(0.33,0.705,grain+0.132*noise(q*0.19));
            let sunFace=(ambient+brightness*direct)*(0.93+0.139*grain);
            let woodland=mix(vec3f(0.057,0.117,0.134),vec3f(0.313,0.411,0.502),grain)*(0.86+brightness*0.78);
            let coverSlope=smoothstep(0.543,0.821,slope+0.084*(longgrain-0.5));
            c=mix(mix(rockFace,sunFace,coverSlope),woodland,firs*0.89);
        }
        if k==14u { c=mix(snow_lighting(n,visibility(p,n),0.,0.),c,smoothstep(65.,158.,dist)); }
    } else if k==14u || k==34u {
        c=snow_lighting(n,visibility(p,n),0.,0.)*base;
    } else if k==13u {
        let grain=textureSample(wood,linear_s,uv).r;
        c=lit(base*(1.+1.15*(grain-0.5)),n,visibility(p,n));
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
        let granite=base*(g*1.84+0.03)*(0.77+0.81*fleck)*vec3f(0.91,0.966,1.);
        let coverage=0.58*n.y+0.42*perturbed.y+0.34*(noise(p.xz*2.2)-0.5)+0.53*(g-0.31)+0.3*(fleck-0.34);
        let ice=smoothstep(0.197,0.405,coverage);
        c=mix(lit(granite,perturbed,sh),snow_lighting(normalize(n+vec3f(0.,0.46,0.)),sh,0.,0.),ice);
    } else {
        let vis=visibility(p,n);
        let gloss=saturate(i.col.a);
        let reflection=reflect(-view,n);
        c=lit(base,n,vis);
        if k==24u {
            let landscape=env(reflection);
            let top=select(base*0.86,vec3f(1.,0.375,0.075),gloss>0.8);
            let low=select(base*0.22+vec3f(0.025,0.055,0.18),vec3f(0.048,0.656,1.07),gloss>0.8);
            let coating=mix(top,low,smoothstep(-0.56,0.65,reflection.y));
            c=landscape*coating*1.21+select(base*0.095,vec3f(0.097,0.058,0.046),gloss>0.8);
            c=mix(c,landscape,0.47*rim);
            c+=(pow(spec,165.)+0.098*pow(spec,29.))*vis;
        }else if k==23u || k==25u || (k>=27u && k<=29u) {
            let coating=select(0.14,0.52,k==25u);
            c=mix(c,env(reflection),coating+0.33*rim);
            c+=pow(spec,127.)*1.27*vis;
        }else if k==21u || k==26u || k==22u {
            let grain=hash(floor(uv*390.))-0.5;
            let weave=0.5*sin(uv.y*1650.+uv.x*348.)*sin(uv.x*1600.-uv.y*323.);
            let fiber=(grain*0.092+weave*0.056)*(1.-smoothstep(1.2,6.,dist));
            let sparkle=pow(1.-saturate(dot(view,n)),3.)*(0.6+0.4*vis);
            let bounce=max(0.,n.y+0.26);
            let fabric=1.+fiber+0.049*(noise(uv*94.)-0.5);
            c*=fabric;
            c+=vec3f(0.14,0.132,0.125)*sparkle+vec3f(0.026,0.035,0.05)*bounce;
            c+=vec3f(0.11,0.134,0.15)*(0.16+0.84*rim)*(0.77+0.23*vis);
            c+=vec3f(0.91,0.939,1.)*pow(spec,18.+gloss*34.)*vis*(0.029+gloss*0.11);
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
        let road = k==1u || k==5u || k==6u;
        let racer = (k>=20u && k<=29u) || k==7u || k==13u || k==15u;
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
        let baseNight=select(vec3f(0.228,0.304,0.517),vec3f(0.44,0.528,0.693),road);
        let lightLevel=select(0.88,0.62,road);
        var factor=baseNight+vec3f(0.79,0.82,0.81)*lightLevel*min(1.15,lux);
        if scene.daylight.w>0.5 {
            // Kaltes Flutlicht hält Schnee, Tore und Fahrspur gut lesbar.
            factor=select(vec3f(0.16,0.22,0.37),vec3f(0.44,0.49,0.58),road)
                +vec3f(0.81,0.83,0.85)*lightLevel*min(1.2,lux);
        }
        if racer {factor=max(factor,vec3f(0.854,0.886,0.978));}
        if k==9u || k==4u || k==18u || k==37u {factor=max(factor,vec3f(0.82,0.89,1.04));}
        if k==8u {factor=vec3f(0.91,0.94,1.);}
        c=c*factor+reflection*vec3f(0.115,0.145,0.155);
        // Die Spur nutzt die im Schneenetz gespeicherte Fahrlinie. Auch am
        // Steilhang verschwindet sie dadurch hinter Kuppen und Schifahrern.
        if k==1u && scene.slalom_guide.y>0. {
            let guide=scene.slalom_guide;
            let ahead=uv.y-guide.x;
            let lateral=abs(uv.x-i.col.r);
            let finish=select(1.,1.-smoothstep(-0.4,0.,uv.y-guide.y),guide.w==0.);
            let visibility=smoothstep(-0.55,0.65,ahead)*(1.-smoothstep(10.,25.,ahead))*finish;
            let amber=vec3f(1.,0.715,0.025)*(0.81+0.19*saturate(c.g));
            let ink=vec3f(0.045,0.115,0.185);
            let gate=abs(uv.y-guide.y);
            let inside=abs(uv.x-guide.z);
            if guide.w>0. && inside<guide.w {
                let dash=1.-smoothstep(0.28,0.35,abs(fract(inside/0.49+0.5)-0.5));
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
        }
        if k==42u {
            let bounce=max(dot(n,normalize(vec3f(0.46,0.78,0.31))),0.);
            let stucco=noise((p.xz+vec2f(0.,p.y))*2.5);
            let warm=vec3f(0.21,0.103,0.042)*lux;
            c=base*(vec3f(0.225,0.255,0.382)*(0.69+bounce*0.77+stucco*0.18)+warm);
        }
        let fog=select(1.-(1.-0.25*(1.-exp(-dist*0.0045)))*(1.-smoothstep(175.,283.,dist)),0.74*(1.-exp(-dist*0.00016)),k==42u || k==44u || k==45u);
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
                    *min(1.,lamp.w)*(1.-exp(-dist*0.024));
            }
            lit+=vec3f(0.075,0.103,0.15)*min(1.1,beams);
        }
        return vec4f(lit,depth);
    }
    let atmo=1.-exp(-dist*0.00305);
    let valley=smoothstep(102.,264.,dist);
    let glow=pow(max(0.,dot(-view,sun)),9.);
    let air=select(vec3f(0.806,0.877,0.935),vec3f(0.827,0.825,0.883),(scene.sun.w==2. && scene.daylight.z<0.5 || scene.sun.w==3. && scene.daylight.z<0.5))+glow*vec3f(0.15,0.08,0.027);
    if scene.sun.w>0.5 {
        let far=1.-exp(-dist*select(0.000097,0.000042,scene.sun.w>=6.));
        let haze=0.22*(1.-exp(-dist*0.0045))+0.77*far;
        let fade=select(haze,1.-(1.-haze)*(1.-smoothstep(182.,282.,dist)),k!=14u && k!=36u && k!=44u && k!=45u);
        if scene.sun.w==20. {
            let valleyMist=1.-exp(-dist*0.00094);
            c=mix(c,air,0.78*valleyMist);
        } else {
            c=mix(c,air,fade);
        }
        if scene.sun.w==4. {
            let valleyMist=exp(-0.000024*(p.y+799.)*(p.y+799.));
            let hazeBand=0.23*valleyMist*smoothstep(215.,1150.,dist);
            c=mix(c,vec3f(0.862,0.924,0.984),hazeBand);
        }
    }else{c=mix(c,air,max(atmo,valley));}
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
    let ray=scene.inv*vec4f(pt,1.,1.);
    return Sky(vec4f(pt,1.,1.),ray.xyz);
}
@fragment fn sky_f(i:Sky)->@location(0) vec4f{
    return vec4f(sky_color(normalize(i.ray)),1.);
}
