// Nach dem MSAA-Resolve, vor dem HUD. Alpha speichert die logarithmische Entfernung.
struct Scene {
    vp: mat4x4f,
    inv: mat4x4f,
    light: mat4x4f,
    close_light: mat4x4f,
    eye: vec4f,
    sun: vec4f,
    lens: vec4f,
    shutter: vec4f, // Weg während der Belichtung und normiertes Renntempo
    sleds: array<vec4f, 8>,
    // Dieselbe Belegung wie in gpu::Scene, bis einschließlich Fisheye.
    lamps: array<vec4f,12>,
    weather: vec4f,
    daylight: vec4f,
    cloud_layer: vec4f, // Versatz in Weltmetern, Höhe, geschlossene Bewölkung
    fisheye: vec4f,
};
@group(0) @binding(0) var frame: texture_2d<f32>;
@group(0) @binding(1) var linear_s: sampler;
@group(0) @binding(2) var<uniform> scene:Scene;
// Wo Äste die Sonne teilweise abschatten, fällt kurz Streulicht ins Objektiv.
// Die große Schattenkarte ist bereits für die Piste gerendert. Einmal pro
// Vollbild-Eckpunkt abtasten, unabhängig von der Bildschirmauflösung.
@group(1) @binding(0) var shadow_map: texture_depth_2d;
fn shaft() -> vec3f {
    let light = scene.vp * vec4f(scene.sun.xyz, 0.);
    let clear = 1. - smoothstep(0.06, 0.63, scene.weather.z + 0.72 * scene.weather.w);
    if scene.lens.w>1.5 || scene.daylight.y > 0.5 || scene.daylight.w < 0. || scene.lens.y > 0. ||
       scene.lens.x < 3. || clear <= 0. || light.w <= -0.07 {
        return vec3f(0.);
    }
    // Etwas seitliches Gegenlicht erreicht die Optik auch noch außerhalb
    // des Bildes. Die Richtung folgt der tatsächlichen Kameraneigung.
    let center = light.xy * vec2f(0.5,-0.5) / max(0.24,light.w);
    let uv = center / max(1., max(abs(center.x),abs(center.y))/0.77);
    let origin = scene.light * vec4f(scene.eye.xyz,1.);
    let v = normalize((scene.inv*vec4f(0.,0.,0.,1.)).xyz);
    let along = (scene.light*vec4f(v,0.)).xyz;
    let size = vec2i(textureDimensions(shadow_map));
    var open = 0.;
    var fringe = 0.;
    // Über mehrere Meter mitteln, damit einzelne Zweignadeln selbst bei
    // hohem Tempo keine Abfolge harter Helligkeitssprünge erzeugen.
    for (var k = -16; k <= 16; k++) {
        let q = f32(k)/16.;
        let pos = origin.xyz + along*(q * 8.);
        let xy = vec2i((pos.xy*vec2f(0.5,-0.5)+0.5)*vec2f(size));
        let z = textureLoad(shadow_map,clamp(xy,vec2i(0),size-vec2i(1)),0);
        let range = (pos.z-z)*268.;
        let cover = smoothstep(2.,6.,range)*(1.-smoothstep(42.,60.,range));
        fringe += cover * abs(q);
        open += (1.-smoothstep(1.7,3.8,range))*max(0., 1.-2.*abs(q));
    }
    let gap = smoothstep(0.08,0.84,open/8.)*smoothstep(0.018,0.28,fringe/17.);
    let angle = smoothstep(-0.07,0.46,light.w);
    let brightness = gap * clear * angle * sun_patch(scene.eye.xyz) * smoothstep(3.,13.,scene.lens.x);
    return vec3f(uv,brightness);
}
struct Film {
    @builtin(position) clip:vec4f,
    @location(0) uv:vec2f,
    @location(1) @interpolate(flat) shaft:vec3f,
}
@vertex fn film_v(@builtin(vertex_index) ix:u32)->Film {
    let pt=vec2f(f32((ix<<1u)&2u),f32(ix&2u))*2.-1.;
    return Film(vec4f(pt,0.,1.),pt*vec2f(0.5,-0.5)+0.5,shaft());
}
fn luminance(rgb:vec3f)->f32{return dot(rgb,vec3f(0.2126,0.7152,0.0722));}
// Einen Weltpunkt mit der Kameraverschiebung erneut projizieren. Die nahen
// Pistenränder ziehen vorbei, entfernte Berge stehen fast still.
fn motion(uv:vec2f,dist:f32)->vec2f {
    let ndc=(uv-0.5)*vec2f(2.,-2.);
    let ray=normalize((scene.inv*vec4f(ndc,0.,1.)).xyz);
    let prev=scene.vp*vec4f(ray*dist+scene.shutter.xyz,1.);
    let flow=(prev.xy/max(0.20,prev.w)-ndc)*vec2f(0.5,-0.5);
    let extent=length(flow*vec2f(scene.lens.z,1.));
    return flow*min(1.,0.033/max(extent,0.0001));
}
// Inverse Abbildung vom Bildschirm in das weiter gerenderte Kamerabild.
// Die flache Mitte behält die Brennweite. Nach außen läuft die Korrektur
// weich auf null, auch die Ecken liegen noch vollständig im Quellbild.
fn lens_uv(uv:vec2f)->vec2f {
    let p=uv*2.-1.;
    let r2=p.x*p.x+(1.-p.x*p.x)*scene.fisheye.z*p.y*p.y;
    let flat=1.-smoothstep(0.08,1.,r2);
    return uv-(uv-0.5)*scene.fisheye.xy*flat;
}
@fragment fn film_f(i:Film)->@location(0) vec4f {
    let uv=lens_uv(i.uv);
    let color=textureSampleLevel(frame,linear_s,uv,0.);
    let pixel=1./vec2f(textureDimensions(frame));
    let dist=exp2(9.*color.a)-1.;
    // Blickfeld vor den Schispitzen und der Fahrer bleiben scharf.
    let margin=abs(i.uv-vec2f(0.5,0.49));
    let edge=max(smoothstep(0.126,0.44,margin.x),smoothstep(0.33,0.53,margin.y));
    let strength=scene.shutter.w*edge;
    var vel=vec2f(0.);
    var exposure=0.;
    if strength>0.001 {
        // An den Flanken wird die Bewegungsbahn mitgestaucht. Nur an
        // nahen Pistenobjekten ausgleichen, Hände und Fernsicht ausnehmen.
        let side=smoothstep(0.17,0.43,margin.x);
        let passing=smoothstep(1.2,3.,dist)*(1.-smoothstep(15.,40.,dist));
        vel=motion(uv,dist)*sqrt(strength)*(1.+scene.fisheye.w*side*passing);
        exposure=smoothstep(0.45,3.8,length(vel/pixel))*strength;
    }
    var c=color.rgb;
    if scene.lens.w<0.5 {
        var glow=vec3f(0.);
        var surround=0.;
        var occ=0.;
        var bokeh=vec3f(0.);
        var count=0.;
        let focus=select(0.74*smoothstep(16.,105.,dist),3.1*smoothstep(3.8,18.,dist),scene.lens.y>0.);
        for(var j=0; j<10; j++){
            let f=f32(j)*0.1+0.05;
            let turn=2.399963*f32(j);
            let dir=vec2f(cos(turn),sin(turn))*sqrt(f);
            let sample_pt=uv+dir*pixel*mix(7.,15.,smoothstep(0.,4.,dist));
            let x=textureSampleLevel(frame,linear_s,sample_pt,0.);
            let z=dist+1.-exp2(9.*x.a);
            // Nur lokale Kontaktverschattung, keine dunklen Außensäume an Silhouetten.
            let scale=0.16+dist*0.014;
            let other=textureSampleLevel(frame,linear_s,2.*uv-sample_pt,0.);
            let opposite=dist+1.-exp2(9.*other.a);
            // Gegenprobe filtert das gleichmäßige Gefälle der Piste heraus.
            let cavity=smoothstep(0.016,0.11,z+clamp(opposite,-scale,scale));
            occ+=cavity*smoothstep(0.009,0.078,z)*(1.-smoothstep(scale,scale*2.7,z));
            let y=luminance(x.rgb);
            surround+=y*0.1;
            glow+=x.rgb*smoothstep(0.856,1.19,y);
            if focus>0. || exposure>0.01{
                let b=textureSampleLevel(frame,linear_s,uv+dir*focus*pixel+vel*(f-0.5),0.);
                let weight=1.-smoothstep(0.045,0.21,abs(b.a-color.a)*(1.+exposure));
                bokeh+=b.rgb*weight;count+=weight;
            }
        }
        if count>0. {c=mix(c,bokeh/count,max(smoothstep(0.,0.9,focus),exposure*0.92));}
        let ao=(1.-0.051*occ*(1.-smoothstep(10.,27.,dist)));
        c*=ao;
        // Begrenzter Lokalkontrast hält Zeichnung im sonnenhellen Schnee.
        let detail=clamp(luminance(c)-surround,-0.092,0.092);
        c*=1.+detail*0.23*(1.-exposure);
        c+=glow*0.008*(vec3f(1.)-c*0.74);
    } else if scene.lens.w>1.5 {
        // Zwei symmetrische Abtastungen am Rand, scharfes Zentrum.
        if exposure>0.1 {
            let a=textureSampleLevel(frame,linear_s,uv-vel*0.16,0.);
            let b=textureSampleLevel(frame,linear_s,uv+vel*0.16,0.);
            let w=1.-smoothstep(vec2f(0.022),vec2f(0.105),abs(vec2f(a.a,b.a)-color.a));
            c+=((a.rgb-c)*w.x+(b.rgb-c)*w.y)*(0.30*exposure);
        }
    } else if exposure>0.1 {
        // Sparmodus ohne Tiefenschärfe, mit kurzer Bewegungsunschärfe.
        var sum=color.rgb;
        var count=1.;
        for(var j=0;j<4;j++){
            let b=textureSampleLevel(frame,linear_s,uv+vel*(f32(j)-1.5)*0.14,0.);
            let weight=1.-smoothstep(0.022,0.105,abs(b.a-color.a));
            sum+=weight*b.rgb;
            count+=weight;
        }
        c=mix(c,sum/count,exposure*0.83);
    }
    if i.shaft.z>0.001 {
        let delta = (uv-0.5-i.shaft.xy)*vec2f(scene.lens.z,1.);
        let d2 = dot(delta,delta);
        let veil = 0.117/(1.+5.7*d2) + 0.088/(1.+51.*d2);
        // Kurzer warmer Lichtsaum, geringe Wirkung in der Mitte der Fahrspur.
        c += max(vec3f(0.), vec3f(1.15,0.94,0.68)-c*0.68)*(veil*i.shaft.z);
    }
    let q=(i.uv-0.5)*vec2f(1.05,0.88);
    c*=1.-0.18*dot(q,q);
    let y=luminance(c);
    // Auf dem 16-Bit-Zwischenbild das Sonnenlicht weich auslaufen lassen.
    // Neutrale Weißpunkte verhindern einen Farbstich auf der Piste.
    c=mix(vec3f(y),c,0.938);
    c=(c-0.368)*1.075+0.368;
    let shoulder=max(c-0.763,vec3f(0.));
    c=min(c,vec3f(0.763))+shoulder/(1.+shoulder*3.55);
    c+=vec3f(0.013,0.019,0.024)*(1.-smoothstep(0.,0.28,y));
    c+=vec3f(0.019,0.011,0.004)*smoothstep(0.43,1.27,y);
    return vec4f(c,1.);
}
