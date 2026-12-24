"""4 m × 4 m verdichteter Rennschnee. Alle Längen in Metern, Höhen im Generator in mm.

blender -b -t 3 -noaudio --factory-startup --python-exit-code 1 --python art/piste/piste.py
Mit -- --probe am Ende zusätzlich die Kameraprobe rendern. Die PNG-Kanäle sind
unabhängige lineare Daten, Zeile 0 ist die erste Zeile in Fahrtrichtung (+Y).
"""
from pathlib import Path
import struct
import sys
import zlib

import bpy
import numpy as np
from mathutils import Vector

HERE = Path(__file__).resolve().parent
MAP = HERE.parents[1] / "assets" / "piste.png"
SIZE = 2048
SIDE = 4.
STEP = SIDE / SIZE
SEED = 274695


def smooth(a, b, v):
    t = np.clip((v - a) / (b - a), 0., 1.)
    return t * t * (3. - 2. * t)


def snow():
    rng = np.random.default_rng(SEED)
    shape = SIZE, SIZE
    pos = (np.arange(SIZE, dtype=np.float32) + 0.5) * STEP
    x, y = pos[None, :], pos[:, None]
    k = (2 * np.pi * np.fft.fftfreq(SIZE, STEP)).astype(np.float32)

    def noise(sx, sy):
        # Periodischer Gaußfilter. Parameter sind die Radien im Ortsraum.
        a = rng.standard_normal(shape, dtype=np.float32)
        f = np.fft.rfft2(a)
        f *= np.exp(-0.5 * (k[:SIZE//2+1] * sx)**2)[None, :]
        f *= np.exp(-0.5 * (k * sy)**2)[:, None]
        a = np.fft.irfft2(f)
        return (a - a.mean()) / a.std()

    # Gröbere Klumpen und stellenweise spiegelnd verdichtete Flächen.
    veins = noise(.023, .087)
    flecks = noise(.006, .009)
    islands = noise(.115, .23) + .55 * veins + .29 * flecks + .22 * noise(.018, .022)
    hard = smooth(-.43, 1.77, islands)
    loose = 1. - hard
    h = (1.42 * noise(.082, .162) + .78 * noise(.030, .056)
         + .41 * veins + .29 * flecks) * (.44 + .56 * loose) - 1.34 * hard

    # Spuren der Fräse. Amplitude, Phase und Verschleiß wechseln entlang
    # und quer zur Piste, die Kämme gehen in der harten Spur fast verloren.
    drift = .0029 * noise(.14, .48) + .0013 * noise(.032, .15)
    phase = (x + drift + .00048 * flecks) * (2 * np.pi * 147 / SIDE)
    ridges = (.5 + .5 * np.cos(phase))**2.25
    worn = smooth(-1.5, 1.4, noise(.10, .45) + .45 * noise(.022, .115))
    h += (ridges - .31) * (.21 + 1.48 * worn) * (.16 + .84 * loose)

    # Bögen mit variablem Aufkantwinkel. Schmale, versetzte Schneiden,
    # verdichteter Belag und ein kleiner, brüchiger Grat an der Außenseite.
    cut = np.zeros_like(h)
    packed = np.zeros_like(h)
    chips = np.zeros_like(h)
    for i in range(19):
        forward = (pos - rng.uniform(0., SIDE) + SIDE/2) % SIDE - SIDE/2
        span = rng.uniform(.72, 1.94)
        rows = np.flatnonzero(abs(forward) < span)
        dy = forward[rows, None]
        angle = rng.uniform(-.16, .16) if i < 10 else rng.uniform(-.54, .54)
        center = (rng.uniform(0., SIDE) + dy * angle + rng.uniform(-.073, .073) * dy**2)
        gauge = rng.uniform(.24, .45)
        for lane in (-1, 1) if i < 12 else (1,):
            strength = rng.uniform(1.7, 6.8) * (1. if i < 12 else .48)
            width = rng.uniform(.0034, .0083)
            fade = smooth(1., .48, abs(dy) / span)
            pressure = fade * np.clip(.76 + .18 * veins[rows] + .1 * flecks[rows], .05, 1.)
            drift = lane * (.5 * gauge + rng.uniform(-.016, .016) * dy)
            # Kürzester seitlicher Abstand auf der Kachel. An den oberen
            # und unteren Enden verschwindet die Spur bereits vor dem Umbruch.
            dx = x - center - drift + .00078 * flecks[rows]
            dx -= SIDE * np.rint(dx / SIDE)
            side = 1. if angle > 0 else -1.
            groove = np.exp(-.5 * (dx / width)**2) * pressure
            base = np.exp(-.5 * ((dx + side * .025) / .025)**2) * pressure
            lip = np.exp(-.5 * ((dx - side * width * 2.38) / (1.42 * width))**2)
            chip = lip * pressure * np.clip(.34 + .17 * flecks[rows], 0., .86)
            cut[rows] = np.maximum(cut[rows], strength * (groove + .19 * base))
            chips[rows] += strength * chip
            packed[rows] = np.maximum(packed[rows], np.maximum(base, groove))
    h += chips - cut

    # Körnchen in aufgeworfenem Schnee, glattere polierte Eisinseln.
    crystal = noise(.00138, .00165)
    fine = rng.standard_normal(shape, dtype=np.float32)
    crumb = np.maximum(flecks + .47 * crystal - 1.12, 0.)**1.65
    sparkle = smooth(1.48, 2.62, crystal + .28 * fine)
    coarse = (.25 + .75 * loose) * (1. - .57 * packed) + np.minimum(.66, chips)
    h += coarse * (.18 * crystal + .108 * fine + .55 * crumb + .25 * sparkle)

    # Normale aus symmetrischen Höhendifferenzen mit periodischem Rand.
    def slope(axis):
        return (np.roll(h, 1, axis) - np.roll(h, -1, axis)) / (2000. * STEP)

    nx, ny = slope(1), slope(0)
    inv = 1. / np.sqrt(1. + nx**2 + ny**2)
    nx *= inv
    ny *= inv

    # Himmelsabschattung aus kleinen Horizontwinkeln in acht Richtungen.
    blocked = np.zeros_like(h)
    for dx, dy in [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)]:
        horizon = np.zeros_like(h)
        for r in (1, 3, 7, 17):
            other = np.roll(h, (r * dy, r * dx), (0, 1))
            delta = (other - h) / (r * 1000. * STEP * (dx**2 + dy**2)**.5)
            np.maximum(horizon, delta, out=horizon)
        blocked += horizon / np.sqrt(1. + horizon**2)
    ao = np.clip(.992 - .094 * blocked - .047 * hard - .031 * packed + .009 * fine, .59, 1.)
    rough = np.clip(.685 - .34 * hard - .111 * packed + .105 * np.minimum(chips, 1.)
                    + .053 * crystal + .025 * fine - .206 * sparkle, .20, .87)
    rgba = np.stack((.5 + .5 * nx, .5 + .5 * ny, ao, rough), axis=-1)
    return h * .001, np.rint(255. * rgba).astype(np.uint8)


def write_map(data):
    # Keine Farbtransformation, kein vormultipliziertes Alpha.
    def chunk(name, body):
        return (struct.pack(">I", len(body)) + name + body
                + struct.pack(">I", zlib.crc32(name + body)))

    header = struct.pack(">IIBBBBB", SIZE, SIZE, 8, 6, 0, 0, 0)
    raw = b"".join(b"\0" + row.tobytes() for row in data)
    png = (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header)
           + chunk(b"IDAT", zlib.compress(raw, 6)) + chunk(b"IEND", b""))
    if not MAP.exists() or MAP.read_bytes() != png:
        MAP.write_bytes(png)

    # Kachelrand wie jede andere Pixelgrenze behandeln.
    for i, channel in enumerate("RGBA"):
        v = data[:, :, i].astype(np.float32) / 255.
        print(channel, "min/mean/std/max", v.min(), v.mean(), v.std(), v.max())
        d = np.abs(v - np.roll(v, 1, axis=0))
        e = np.abs(v - np.roll(v, 1, axis=1))
        print("  Naht/Durchschnitt x,y", e[:, 0].mean()/e.mean(), d[0].mean()/d.mean())
        assert e[:, 0].mean() < 1.7 * e.mean() and d[0].mean() < 1.7 * d.mean()


def material():
    mat = bpy.data.materials.new("Rennschnee · Pressung und Kristalle")
    nodes = mat.node_tree.nodes
    link = mat.node_tree.links.new
    shader = nodes.get("Principled BSDF")
    shader.location = 580, 280
    nodes.get("Material Output").location = 960, 280
    shader.inputs["IOR"].default_value = 1.31
    shader.inputs["Subsurface Weight"].default_value = .072
    shader.inputs["Subsurface Scale"].default_value = .015

    def node(kind, x, y, label=""):
        n = nodes.new("ShaderNode" + kind)
        n.location = x, y
        n.label = label
        return n

    tex = node("TexImage", -1400, 330, "RG Neigung · B Himmelslicht · A Rauheit")
    tex.image = bpy.data.images.load(str(MAP))
    tex.image.colorspace_settings.name = "Non-Color"
    tex.image.alpha_mode = "CHANNEL_PACKED"
    tex.extension = "REPEAT"
    uv = node("TexCoord", -1650, 330)
    link(uv.outputs["UV"], tex.inputs[0])
    rgb = node("SeparateColor", -1050, 390)
    link(tex.outputs["Color"], rgb.inputs["Color"])
    shade = node("VectorMath", -480, 415, "Albedo")
    shade.operation = "SCALE"
    shade.inputs[0].default_value = (.78, .843, .894)
    link(rgb.outputs["Blue"], shade.inputs["Scale"])
    link(shade.outputs[0], shader.inputs["Base Color"])
    link(tex.outputs["Alpha"], shader.inputs["Roughness"])

    # Z aus X und Y rekonstruieren. Objektraum vermeidet die doppelte
    # Neigung durch das reliefierte Gitter und die feine Normalentextur.
    xy = node("CombineXYZ", -1050, -20)
    link(rgb.outputs["Red"], xy.inputs[0])
    link(rgb.outputs["Green"], xy.inputs[1])
    decode = node("VectorMath", -850, -20)
    decode.operation = "MULTIPLY_ADD"
    decode.inputs[1].default_value = (2., 2., 0.)
    decode.inputs[2].default_value = (-1., -1., 0.)
    link(xy.outputs[0], decode.inputs[0])
    dot = node("VectorMath", -630, -20)
    dot.operation = "DOT_PRODUCT"
    link(decode.outputs[0], dot.inputs[0])
    link(decode.outputs[0], dot.inputs[1])
    z2 = node("Math", -410, -20, "1 − x² − y²")
    z2.operation = "SUBTRACT"
    z2.inputs[0].default_value = 1.
    link(dot.outputs["Value"], z2.inputs[1])
    z = node("Math", -220, -20, "Z")
    z.operation = "SQRT"
    link(z2.outputs[0], z.inputs[0])
    normal = node("VectorMath", 170, -180)
    normal.operation = "ADD"
    offset = node("CombineXYZ", -30, -70)
    link(z.outputs[0], offset.inputs[2])
    link(decode.outputs[0], normal.inputs[0])
    link(offset.outputs[0], normal.inputs[1])
    world = node("VectorTransform", 365, -160)
    world.vector_type = "NORMAL"
    world.convert_from = "OBJECT"
    world.convert_to = "WORLD"
    link(normal.outputs[0], world.inputs[0])
    link(world.outputs[0], shader.inputs["Normal"])
    return mat


def sample_scene(h):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.preferences.filepaths.save_version = 0
    scene = bpy.context.scene
    scene.unit_settings.system = "METRIC"
    grid = 256
    block = SIZE // grid
    # In jeder Zelle die um die Stützstelle liegenden Höhen mitteln.
    heights = np.roll(h, block // 2, (0, 1))
    heights = heights.reshape(grid, block, grid, block).mean(axis=(1, 3))
    bpy.ops.mesh.primitive_grid_add(x_subdivisions=grid, y_subdivisions=grid,
                                    size=SIDE, calc_uvs=False)
    sample = bpy.context.object
    sample.name = "Pistenprobe · 4 × 4 m"
    mesh = sample.data
    assert len(mesh.vertices) == (grid + 1)**2
    coords = np.empty((len(mesh.vertices), 3), dtype=np.float32)
    mesh.vertices.foreach_get("co", coords.ravel())
    uv = coords[:, :2] / SIDE + .5
    i, j = np.rint(uv * grid).astype(int).T % grid
    coords[:, 2] = heights[j, i]
    mesh.vertices.foreach_set("co", coords.ravel())
    uv[:, 1] = 1. - uv[:, 1]
    loop_ids = np.empty(len(mesh.loops), dtype=np.int32)
    mesh.loops.foreach_get("vertex_index", loop_ids)
    layer = mesh.uv_layers.new(name="4m")
    layer.uv.foreach_set("vector", uv[loop_ids].ravel())
    mesh.update()
    bpy.ops.object.shade_smooth()
    mat = material()
    sample.data.materials.append(mat)

    scene.world = bpy.data.worlds.new("Winterhimmel")
    bg = scene.world.node_tree.nodes.get("Background")
    bg.inputs["Color"].default_value = (.58, .737, 1., 1.)
    bg.inputs["Strength"].default_value = .66
    scene.view_settings.exposure = .83
    bpy.ops.object.light_add(type="SUN", location=(3.5, 2., 3.))
    sun = bpy.context.object
    sun.name = "Wintersonne"
    sun.data.energy = 5.15
    sun.data.angle = .013
    sun.data.color = (1., .918, .802)
    sun.rotation_euler = Vector((-1., -.26, -.44)).to_track_quat("-Z", "Y").to_euler()
    bpy.ops.object.camera_add(location=(.02, -1.60, .65))
    cam = scene.camera = bpy.context.object
    cam.name = "Streiflicht · 65 cm"
    cam.rotation_euler = (Vector((.12, -.46, 0.)) - cam.location).to_track_quat("-Z", "Y").to_euler()
    cam.data.lens = 47.
    cam.data.clip_start = .005
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 24
    scene.cycles.max_bounces = 2
    scene.cycles.use_denoising = False
    scene.render.resolution_x = 1024
    scene.render.resolution_y = 600
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.use_file_extension = True
    scene.render.filepath = "//probe.png"
    bpy.ops.object.select_all(action="DESELECT")
    sample.select_set(True)
    bpy.context.view_layer.objects.active = sample
    # Die Bilddatei bleibt über einen relativen Pfad mit dem Spiel verbunden.
    image = next(n.image for n in mat.node_tree.nodes if n.type == 'TEX_IMAGE')
    image.filepath_raw = "//../../assets/piste.png"
    bpy.ops.wm.save_as_mainfile(filepath=str(HERE / "piste.blend"), compress=True, relative_remap=False)
    if "--probe" in sys.argv:
        bpy.ops.wm.open_mainfile(filepath=str(HERE / "piste.blend"))
        assert Path(bpy.path.abspath(bpy.data.images["piste.png"].filepath)).resolve() == MAP
        bpy.ops.render.render(write_still=True)


if __name__ == "__main__":
    height, data = snow()
    print("Relief in mm", height.min()*1000, height.max()*1000)
    write_map(data)
    sample_scene(height)
