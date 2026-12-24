"""Lichtatlas für Gipfelsturm, UE 5.9 Geometry Script. Kein Editorfenster nötig.
Input aus gipfelsturm --lichtmodell. 33 Messpunkte je Querschnitt, alle 2 m.
Die Sonne der Originalstrecke sowie zwei Wetter-Sonnenstände belegen RGB.
Alpha enthält das unverschattete Himmelslicht der Umgebung.
"""
import math
from pathlib import Path
import struct
import zlib

import unreal as ue

ROOT = Path(__file__).resolve().parent
PROJECT = ROOT.parents[1]
COLUMNS, HEIGHT, COURSES = 33, 2304, 19


def write_map(pixels):
    width = COLUMNS * COURSES
    def chunk(tag, body):
        return struct.pack('>I', len(body)) + tag + body + struct.pack('>I', zlib.crc32(tag+body))
    rows = b''.join(b'\x00' + pixels[y*width*4:(y+1)*width*4] for y in range(HEIGHT))
    png = b'\x89PNG\r\n\x1a\n'
    png += chunk(b'IHDR', struct.pack('>IIBBBBB',width,HEIGHT,8,6,0,0,0))
    png += chunk(b'IDAT', zlib.compress(rows, 7)) + chunk(b'IEND', b'')
    (PROJECT / 'assets' / 'alpinlicht.png').write_bytes(png)


def bake(path):
    data = path.read_bytes()
    nv, nt, ns, *sun = struct.unpack_from('<IIIfff', data)
    assert len(data)==24+12*(nv+nt+ns) and ns % COLUMNS == 0
    def triples(offset, size, fmt):
        return struct.iter_unpack(fmt, data[24+12*offset:24+12*(offset+size)])
    buffers = ue.GeometryScriptSimpleMeshBuffers()
    buffers.vertices = [ue.Vector(*p) for p in triples(0,nv,'<fff')]
    buffers.triangles = [ue.IntVector(*t) for t in triples(nv,nt,'<iii')]
    mesh = ue.DynamicMesh()
    mesh.append_buffers_to_mesh(buffers)
    _, bvh = mesh.build_bvh_for_mesh()
    lists=ue.GeometryScript_List
    starts = lists.convert_array_to_vector_list([ue.Vector(*p) for p in triples(nv+nt,ns,'<fff')])
    options=ue.GeometryScriptSpatialQueryOptions()

    def trace(x,y,z):
        length=math.sqrt(x*x+y*y+z*z)
        rays=lists.convert_array_to_vector_list([ue.Vector(x/length,y/length,z/length)])
        result = mesh.find_nearest_ray_intersections_with_mesh(bvh,starts,rays,options)
        return lists.convert_scalar_list_to_array(result[3])

    # Nahschatten kommen in voller Auflösung aus den Echtzeit-Schattenkarten.
    # Für entfernte Bergrücken wird die geometrische Sicht zur Sonne gespeichert.
    pixels=bytearray(ns*4)
    for k,d in enumerate((sun,(-0.49,-0.68,0.56),(-0.49,-0.68,0.85))):
        hits = trace(*d)
        pixels[k::4]=bytes(255 if h==0 else round(255*max(0.,min(1.,(6500.-h)/4500.))) for h in hits)
    # Gleichmäßig verteilte Richtungen am unteren Himmelshalbraum. Nahe
    # Fichten und Böschungen nehmen der Piste besonders viel Umgebungslicht.
    n=18
    weights = [0.]*ns
    for j in range(n):
        angle=2.399963*j
        pitch=0.19+0.78*((j*7)%n)/n
        hits=trace(math.sin(angle),math.cos(angle),math.tan(pitch))
        for i,h in enumerate(hits):
            if h>0:
                weights[i]+=0.4+0.6/(1.+h/5500.)
    pixels[3::4]=bytes(round(255*(1.-v/n)) for v in weights)
    assert len(pixels)==ns*4 and min(pixels[3::4])<255
    ue.log(f'[Licht] {path.stem}: {ns*(n+3):,} rays, sky {sum(pixels[3::4])/ns:.1f}, sun {sum(pixels[0::4])/ns:.1f}')
    return pixels


def main():
    stride=4*COLUMNS
    atlas=bytearray([255])*(stride*COURSES*HEIGHT)
    for course in range(COURSES):
        pixels=bake(ROOT/'Intermediate'/'Input'/f'{course:02}.bin')
        assert len(pixels)<=HEIGHT*stride
        for row in range(HEIGHT):
            offset=min(row*stride,len(pixels)-stride)
            index=(row*COURSES+course)*stride
            atlas[index:index+stride]=pixels[offset:offset+stride]
        ue.SystemLibrary.collect_garbage()
    write_map(atlas)
    ue.log('[Licht] Atlas geschrieben')


if __name__ == '__main__':
    main()
