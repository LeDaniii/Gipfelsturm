// Eine Kachel über 4,6 km. Dieselbe Wolke, die im Himmel vor die Sonne
// zieht, trifft über den Sonnenstrahl auf Schnee, Wald, Fahrer und Linse.
@group(1) @binding(3) var cloud_field: texture_2d<f32>;
@group(1) @binding(4) var cloud_sampler: sampler;

fn cloud_uv(p: vec3f, ray: vec3f) -> vec2f {
    let travel = max(0., scene.cloud_layer.z - p.y) / max(ray.y, 0.045);
    return (p.xz + ray.xz * travel + scene.cloud_layer.xy) / 4608.;
}
fn cloud_opacity(density: f32) -> f32 {
    let overcast = scene.cloud_layer.w;
    let edge = 0.584 + scene.daylight.x * 0.15 - overcast * 0.14;
    return mix(smoothstep(edge - 0.115, edge + 0.093, density), 1., overcast * overcast);
}
// Die Sonnenstrahlen schneiden die Schicht schräg. Der breite Mittelteil
// und zwei schmalere Bänder geben ihr auch bei tiefem Licht eine weiche Kante.
fn layer_depth(ray: vec3f) -> vec2f {
    return ray.xz * (28. / 4608.) / max(ray.y, 0.075);
}
fn sun_patch(p: vec3f) -> f32 {
    if scene.daylight.y > 0.5 { return 1.; }
    let uv = cloud_uv(p, scene.sun.xyz);
    let layers = textureSampleLevel(cloud_field, cloud_sampler, uv, 1.);
    let core = cloud_opacity(layers.r);
    let edges = cloud_opacity(layers.b-0.09) + cloud_opacity(layers.a-0.09);
    let opacity = core + (1.-core) * (0.50 * edges);
    let below = smoothstep(0., 120., scene.cloud_layer.z - p.y);
    return 1. - below * opacity * (0.94 - 0.16 * scene.daylight.x);
}
