// Bei den Häusern ist eine UV-Einheit eine Fensterachse bzw. ein Stockwerk.
// Die Glasscheiben sind Teil der Wand, dadurch flimmern sie auch aus dem
// Starthang nicht gegen die dahinterliegende Fassade.
fn town_material(i: Pixel, sun: vec3f, dist: f32) -> vec3f {
    let n=normalize(i.n);
    let uv=i.uv;
    let seed=i.col.a;
    let direct=max(0.,dot(n,sun))*sun_patch(i.p);
    let sunlit=vec3f(0.54,0.61,0.71)+vec3f(0.67,0.57,0.46)*direct;
    if i.kind==48u {
        // Schneereste am First. Die Traufe hat einen dunkleren, nassen Saum.
        let grain=noise(i.p.xz*0.52+seed);
        let rim=1.-smoothstep(0.,0.12,uv.y);
        let cover=smoothstep(0.43,0.76,grain*0.5+uv.y*0.28+0.65*seed);
        let tile=mix(i.col.rgb,vec3f(0.89,0.925,0.96),cover);
        return tile*sunlit*(0.89+0.10*grain-0.18*rim);
    }
    let pane=abs(fract(uv)-0.5);
    let aa=clamp(0.00026*dist,0.024,0.28);
    let glass=1.-smoothstep(-aa,aa,max(pane.x-0.204,pane.y-0.286));
    let shutter=(1.-smoothstep(-aa,aa,max(pane.x-0.363,pane.y-0.302)))*step(0.41,seed);
    let timber=vec3f(0.36,0.215,0.157)+vec3f(0.13,0.105,0.08)*seed;
    let upper=(1.-smoothstep(0.95,1.05,uv.y))*step(0.63,seed);
    let clay=mix(i.col.rgb,timber,upper);
    let shade=0.61+0.39*smoothstep(0.,0.39,uv.y);
    let wall=mix(clay,timber,shutter)*sunlit*shade;
    let glow=hash(floor(uv)+seed*31.);
    let sky=vec3f(0.064,0.135,0.193)+vec3f(0.119,0.14,0.18)*glow;
    let room=select(sky,vec3f(1.45,0.98,0.49),glow>0.67 && scene.daylight.y>0.5);
    let resolved=mix(wall,room,glass);
    return mix(resolved,clay*sunlit*0.78,smoothstep(650.,1530.,dist));
}

// Derselbe Bogen wie im Grundstücksraster. Die Straßen werden direkt auf das
// Relief gemalt und liegen damit auch bei geringer Tiefenauflösung im Schnee.
fn town_ground(c: vec3f, p: vec3f, shade: f32, dist: f32) -> vec3f {
    let q=p.xz-vec2f(1470.,-2310.);
    let base=c*(vec3f(1.)-vec3f(0.54,0.465,0.386)*shade);
    if p.y> -817. || abs(q.x)>1030. || abs(q.y)>1390. {return base;}
    let along=dot(q,vec2f(0.385,0.923));
    let offset=58.*(1.-smoothstep(45.,280.,abs(along+142.)));
    let across=dot(q,vec2f(0.923,-0.385))-53.*sin(along*0.006)-0.075*along-offset;
    let lane=abs(along-94.-39.*cos(across*0.014));
    let span=1.-smoothstep(365.,512.,abs(across));
    let lengthFade=1.-smoothstep(830.,1120.,abs(along));
    let aa=clamp(dist*0.0017,0.8,4.);
    let main=(1.-smoothstep(5.-aa,5.+aa,abs(across)))*lengthFade;
    let side=(1.-smoothstep(3.2-aa,3.2+aa,lane))*span;
    let outskirts=smoothstep(205.,267.,length(p.xz-vec2f(1110.,-2010.)));
    let tarmac=mix(vec3f(0.285,0.31,0.35),vec3f(0.51,0.55,0.61),scene.weather.y);
    return mix(base,tarmac*(1.-shade*0.31),max(main,side)*outskirts*0.92);
}
