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
};
@group(0) @binding(0) var frame: texture_2d<f32>;
@group(0) @binding(1) var linear_s: sampler;
@group(0) @binding(2) var<uniform> scene:Scene;
struct Film {
    @builtin(position) clip:vec4f,
    @location(0) uv:vec2f,
}
@vertex fn film_v(@builtin(vertex_index) ix:u32)->Film {
    let pt=vec2f(f32((ix<<1u)&2u),f32(ix&2u))*2.-1.;
    return Film(vec4f(pt,0.,1.),pt*vec2f(0.5,-0.5)+0.5);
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
@fragment fn film_f(i:Film)->@location(0) vec4f {
    let color=textureSampleLevel(frame,linear_s,i.uv,0.);
    let pixel=1./vec2f(textureDimensions(frame));
    let dist=exp2(9.*color.a)-1.;
    // Blickfeld vor den Schispitzen und der Fahrer bleiben scharf.
    let margin=abs(i.uv-vec2f(0.5,0.49));
    let edge=max(smoothstep(0.126,0.44,margin.x),smoothstep(0.33,0.53,margin.y));
    let strength=scene.shutter.w*edge;
    var vel=vec2f(0.);
    var exposure=0.;
    if strength>0.001 {
        vel=motion(i.uv,dist)*sqrt(strength);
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
            let sample_pt=i.uv+dir*pixel*mix(7.,15.,smoothstep(0.,4.,dist));
            let x=textureSampleLevel(frame,linear_s,sample_pt,0.);
            let z=dist+1.-exp2(9.*x.a);
            // Nur lokale Kontaktverschattung, keine dunklen Außensäume an Silhouetten.
            let scale=0.16+dist*0.014;
            let other=textureSampleLevel(frame,linear_s,2.*i.uv-sample_pt,0.);
            let opposite=dist+1.-exp2(9.*other.a);
            // Gegenprobe filtert das gleichmäßige Gefälle der Piste heraus.
            let cavity=smoothstep(0.016,0.11,z+clamp(opposite,-scale,scale));
            occ+=cavity*smoothstep(0.009,0.078,z)*(1.-smoothstep(scale,scale*2.7,z));
            let y=luminance(x.rgb);
            surround+=y*0.1;
            glow+=x.rgb*smoothstep(0.856,1.19,y);
            if focus>0. || exposure>0.01{
                let b=textureSampleLevel(frame,linear_s,i.uv+dir*focus*pixel+vel*(f-0.5),0.);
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
    } else if exposure>0.1 {
        // Sparmodus ohne Tiefenschärfe, mit kurzer Bewegungsunschärfe.
        var sum=color.rgb;
        var count=1.;
        for(var j=0;j<4;j++){
            let b=textureSampleLevel(frame,linear_s,i.uv+vel*(f32(j)-1.5)*0.14,0.);
            let weight=1.-smoothstep(0.022,0.105,abs(b.a-color.a));
            sum+=weight*b.rgb;
            count+=weight;
        }
        c=mix(c,sum/count,exposure*0.83);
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
