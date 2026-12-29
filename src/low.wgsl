// Der Ferne genügen eine geneigte Schneedecke, Fels, Wald und Luftperspektive.
fn far_slope(i:Pixel,dist:f32)->vec3f {
    let n=normalize(i.n);
    let uv=(i.p.xz+vec2f(0.7,-0.52)*i.p.y);
    let stone=textureSample(cliff,linear_s,uv*0.013).r;
    let grove=textureSample(snow,linear_s,uv*0.0025).r;
    let direct=sun_patch(i.p);
    let sun=max(0.,dot(n,scene.sun.xyz))*direct;
    let snowline=smoothstep(0.45,0.78,n.y+0.21*(stone-0.5));
    let shade=vec3f(0.4,0.52,0.69)+vec3f(0.75,0.64,0.51)*sun;
    let wood=smoothstep(0.45,0.69,grove+0.25*(stone-0.5))*(1.-smoothstep(-230.,100.,i.p.y))*smoothstep(70.,200.,dist);
    return mix(shade*mix(0.39,1.,snowline)*(0.85+0.32*stone),vec3f(0.16,0.237,0.31)*(0.79+sun*0.65),wood*0.91);
}
fn low_tree(i:Pixel,dist:f32)->vec3f {
    let b=textureSample(forest,linear_s,i.uv);
    if b.a<mix(0.34,0.24,smoothstep(52.,145.,dist)){discard;}
    let leaf=b.rgb*i.col.rgb/max(0.73,b.a);
    return leaf*mix(vec3f(0.41,0.49,0.65),vec3f(1.38,1.25,1.11),saturate((1.-i.uv.y)*1.13))+vec3f(0.013,0.022,0.036);
}

// Der Talboden, Hütten und Gipfel teilen sich die Luftperspektive.
// Separate Programme halten die Arbeit pro Sichtstrahl überschaubar.
@fragment fn low_scenery(i:Pixel)->@location(0) vec4f {
    let k=i.kind;
    let dist=distance(scene.eye.xyz,i.p);
    let depth=saturate(log2(1.+dist)/9.);
    var c=i.col.rgb;
    if k==14u || k==36u {
        c=far_slope(i,dist);
        if k==14u && scene.sun.w==0. { c*=1.-0.42*i.col.a; }
    } else if k==2u || k==49u {
        c=low_tree(i,dist);
    } else if k==47u || k==48u {
        c=town_material(i,scene.sun.xyz,dist);
    } else if k==34u {
        c*=snow_lighting(normalize(i.n),sun_patch(i.p),0.,0.);
    } else {
        c*=0.68+0.38*saturate(dot(i.n,scene.sun.xyz));
    }
    let night=scene.daylight.y>0.5;
    var mist=vec3f(0.52,0.666,0.81);
    if night {
        if k!=39u && k!=40u && k!=41u {
            c*=vec3f(0.16,0.21,0.34);
        }
        mist=vec3f(0.061,0.085,0.137);
    }
    let fog=1.-exp(-dist*(0.00015+scene.weather.z*0.015));
    return vec4f(mix(c,mist,fog),depth);
}

fn low_atmosphere(i:Pixel,color:vec3f,dist:f32)->vec4f {
    let k=i.kind;
    var c=color;
    var air=vec3f(0.79,0.864,0.942);
    var fog=0.35*(1.-exp(-dist*0.0025));
    if scene.daylight.y>0.5 {
        let road=k==1u || k==5u || k==6u || k==55u;
        var lux=0.;
        if dist<285. {
            for (var j=0u;j<12u;j++){
                let source=scene.lamps[j];
                let v=source.xyz-i.p;
                let d2=dot(v,v);
                let beam=source.w*(1.-smoothstep(600.,3969.,d2))/(1.+0.0025*d2);
                lux+=select(beam,1.-smoothstep(4.,38.,d2),source.w<0.);
            }
        }
        var factor=select(vec3f(0.18,0.24,0.4),vec3f(0.45,0.51,0.64),road)+min(lux,1.22)*0.54;
        if k==4u || k==9u || k==18u || k==37u || (k>=20u && k<=31u) || k==52u || k==53u {
            factor=max(factor,vec3f(0.83,0.89,0.99));
        }
        if k!=50u && k!=19u && k!=41u && k!=40u && k!=39u {c*=factor;}
        air=vec3f(0.099,0.146,0.244);
        fog=1.-exp(-dist*0.0016);
    }
    if scene.weather.z>0. {
        fog=max(fog,1.-exp(-scene.weather.z*max(0.,dist-6.)*0.021));
    }
    return vec4f(mix(c,air,fog),saturate(log2(1.+dist)/9.));
}

// Nur geometrisch nahe Modelle erhalten Glanz, Nähte und Kontaktlicht.
@fragment fn low_rider(i:Pixel)->@location(0) vec4f {
    let k=i.kind;
    if k==46u {discard;}
    let v=scene.eye.xyz-i.p;
    let dist=length(v);
    let n=normalize(i.n);
    let view=v/max(0.001,dist);
    var base=i.col.rgb;
    var c=base;
    if k==4u || k==9u {
        c=sign_color(k,i.uv,i.p,base);
    } else if k==7u {
        if (u32(i.clip.x)+u32(i.clip.y))%3u!=0u {discard;}
        c=vec3f(0.066,0.732,0.893);
    } else if k==8u {
        if length(i.uv-0.5)>0.47 {discard;}
    } else if k==6u || k==55u {
        let shade=visibility(i.p,n)*terrain_at(i.uv,scene.piste.z).x;
        c=snow_lighting(n,shade,0.,0.)*select(0.85+0.2*i.col.w,0.73+0.25*i.uv.x,k==6u);
    } else if k==37u {
        c=flag_color(i.uv,n,i.p,view);
    } else if k==50u || k==19u {
        c=base*1.35;
    } else {
        if k>=27u && k<=29u {base=ski_graphic(k,base);}
        let vis=visibility(i.p,n)*terrain_at(scene.piste.xy,scene.piste.z).x;
        let spec=saturate(dot(normalize(view+scene.sun.xyz),n));
        let rim=pow(1.-saturate(dot(n,view)),4.);
        c=lit(base,n,vis)+vis*pow(spec,42.)*i.col.a*0.71+rim*0.046;
        if k==31u {
            let mm=i.uv*1000.;
            let seam=1.-smoothstep(0.16,1.19,abs(mm.y));
            let grain=textureSample(cliff_n,linear_s,i.uv*11.).y-0.5;
            c*=1.06+0.17*grain-0.34*seam;
        } else if k==24u || k==23u || k==25u {
            let reflection=reflect(-view,n);
            c=mix(c,env(reflection),select(0.22,0.64,k==24u)+0.22*rim);
        }
    }
    return low_atmosphere(i,c,dist);
}

fn low_snow(i:Pixel,n:vec3f,dist:f32)->vec3f {
    let uv=i.uv;
    let axis=uv.x-select(i.col.r,i.col.b,scene.piste.w>0.5);
    let grain=textureSample(snow,linear_s,uv*vec2f(0.117,0.056)).rg*2.-1.;
    let detail=textureSample(corduroy,linear_s,uv*0.25);
    let shade=i.deposit;
    var light=shade.x;
    if dist<34. {
        let q=scene.close_light*vec4f(i.p+n*0.003,1.);
        let xy=q.xy*vec2f(0.5,-0.5)+0.5;
        let penumbra=textureSampleCompareLevel(close_shadows,pcf,xy,q.z-0.00009);
        light*=mix(1.,penumbra,falloff(q));
    }
    let ice=mix(i.col.g*(1.-scene.weather.y),1.,scene.weather.x);
    let traffic=(1.-scene.weather.y*0.78)*(1.-smoothstep(19.,59.,dist));
    let cuts=edge_marks(vec2f(axis,uv.y),traffic*i.bend,fwidth(uv),grain)*traffic;
    var tint=vec3f(0.966,0.987,1.);
    let lip=scene.jumps;
    let jump=select(select(lip.x,lip.y,uv.y>lip.x+53.),select(lip.z,lip.w,uv.y>lip.z+53.),uv.y>lip.y+53.);
    if scene.piste.w>=0. || abs(abs(axis)-i.col.b)<1.6 || abs(uv.y-jump-13.)<42. {
        tint=slope_paint(i,uv,axis,grain,grain,grain,grain,cuts);
    }
    let groom=traffic*(1.-ice)*0.67*(detail.b/0.923-1.);
    let ao=mix(0.48+0.52*shade.y,1.,light*0.63);
    var c=snow_lighting(n,light,0.,0.)+0.086*(1.-light);
    c*=mix(vec3f(1.),vec3f(0.691,0.842,0.985),ice);
    c*=tint*ao*(0.981+0.06*grain.r+groom-0.22*cuts.x+0.12*cuts.y);
    if dist<3. {
        let center=scene.sleds[0];
        let offset=(i.p.xz-center.xz)*vec2f(2.04,1.26);
        let ao_contact=max(0.,1.-dot(offset,offset));
        c*=1.-0.64*max(0.,1.-center.w)*ao_contact*ao_contact;
    }
    return c;
}

@fragment fn low_fragment(i:Pixel)->@location(0) vec4f {
    lod_mask(i);
    let k=i.kind;
    let p=i.p;
    let dist=distance(scene.eye.xyz,p);
    let n=normalize(i.n);
    var c=i.col.rgb;
    if k==1u {
        c=low_snow(i,n,dist);
    } else if k==2u || k==49u {
        c=low_tree(i,dist);
    } else if k==37u {
        c=flag_color(i.uv,n,p,normalize(scene.eye.xyz-p));
    } else if k==4u || k==9u {
        c=sign_color(k,i.uv,p,c);
    } else if k==5u {
        c=mix(vec3f(0.80,0.843,0.888),c,0.35)*(0.72+0.28*sun_patch(p));
    } else if k==18u {
        c=chevron(i.uv,p,n,c);
    } else if k==53u {
        let column=floor(i.uv.y/7.);
        let tile=vec2f((i.uv.x+column)/4.,i.uv.y/7.-column);
        if textureSample(banners,linear_s,tile).r<0.37 {discard;}
    } else if k==50u || k==19u {
        c*=1.26;
    } else if k==16u {
        let grain=textureSample(cliff,linear_s,(p.xz+vec2f(0.73,-0.52)*p.y)*0.18).r;
        c=mix(lit(c,n,1.)*(grain+0.44),snow_lighting(n,1.,0.,0.),smoothstep(0.4,0.75,n.y+grain*0.23));
    } else {
        if k==13u { c*=0.47+textureSample(wood,linear_s,i.uv).r; }
        c=lit(c,n,1.);
    }
    if k==1u && scene.slalom_guide.y>0. { c=slalom_line(c,i); }
    return low_atmosphere(i,c,dist);
}
