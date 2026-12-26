"""Export aus Rennhandschuh.blend mit Blender im Hintergrund.
blender -b art/fahrer/Rennhandschuh.blend -P art/fahrer/export_glove.py
Die beiden lokalen Achsensysteme entsprechen dem Stock- und dem Armknochen.
Die Objektdrehung der Manschette dient in Blender nur der Passprobe.
"""
from pathlib import Path
import struct
import bpy
from mathutils import Vector


def pack(values, scale):
    return [int(round(value * scale)) for value in values]


def check_grip(hand):
    """+Y zeigt zur Griffkappe. Die Vorlage muss eine rechte Hand sein."""
    def center(name):
        group = hand.vertex_groups[name + "_R"].index
        samples = [(v.co, g.weight) for v in hand.data.vertices for g in v.groups if g.group == group]
        total = sum(w for _, w in samples)
        if total <= 0:
            raise ValueError(f"{name} hat keine Gewichte")
        return sum((p * w for p, w in samples), Vector()) / total

    previous = float("inf")
    for finger in ("Index", "Middle", "Ring", "Little"):
        a, b, c = [center(finger + "_" + part) for part in ("Proximal", "Intermediate", "Distal")]
        if not (a.y < previous and a.cross(b).y > 0 and b.cross(c).y > 0):
            raise ValueError(f"Falsche Reihenfolge oder Griffrichtung bei {finger}")
        previous = a.y
    thumb = center("Thumb_Proximal")
    if thumb.y <= 0 or thumb.cross(center("Thumb_Distal")).y >= 0:
        raise ValueError("Der Daumen muss an der Griffkappe gegen die Finger greifen")
    # +Z zeigt im Spiel nach oben, +X bei der rechten Hand nach außen.
    back, knuckle = center("Middle_Metacarpal"), center("Middle_Proximal")
    if not (back.z > 0.02 and abs(back.x) < back.z and knuckle.x > 0.02 and thumb.x < -0.02):
        raise ValueError("Handrücken nach oben, Finger nach außen, Daumen nach innen drehen")


def cut(name):
    mesh = bpy.data.objects[name].data
    mesh.calc_loop_triangles()
    leather = mesh.color_attributes["Leder"]
    seam = mesh.attributes["Naht"].data
    # Der Handschuh hat ein durchgehendes Netz. Nur an Farbgrenzen sind
    # im Spielformat zwei Punkte mit derselben glatten Normale nötig.
    def vertex(index, color_index):
        v = mesh.vertices[index]
        return struct.pack(
            "<6h4B2h", *pack(v.co, 100000), *pack(v.normal, 32767),
            *pack(leather.data[color_index].color_srgb, 255), *pack(seam[index].vector, 100000)
        )

    if leather.domain == "POINT":
        vertices = [vertex(i, i) for i in range(len(mesh.vertices))]
        indices = [i for tri in mesh.loop_triangles for i in tri.vertices]
    else:
        lookup = {}
        indices = []
        for tri in mesh.loop_triangles:
            for i, loop in zip(tri.vertices, tri.loops):
                packed = vertex(i, loop)
                indices.append(lookup.setdefault(packed, len(lookup)))
        vertices = lookup.keys()
    return (struct.pack("<II", len(vertices), len(indices)) + b"".join(vertices)
            + struct.pack(f"<{len(indices)}H", *indices))


check_grip(bpy.data.objects["Griff"])
path = Path(__file__).resolve().parents[2] / "assets" / "rennhandschuh.bin"
path.write_bytes(b"GHS1" + cut("Griff") + cut("Manschette"))
