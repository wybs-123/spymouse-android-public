"""Format-convert the user's iPad icons and normalize legacy font cmap tables."""
from pathlib import Path
import sys, zipfile, struct, zlib, math
ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT.parent/'spymousehd-ipa-android'))
from src.ipa_assets import _decode_png_rgba
from fontTools.ttLib import TTFont
from fontTools.ttLib.tables.DefaultTable import DefaultTable

def chunk(kind,data):
    return struct.pack('>I',len(data))+kind+data+struct.pack('>I',zlib.crc32(kind+data)&0xffffffff)

def convert_icon(source,destination):
    w,h,pixels=_decode_png_rgba(source)
    raw=b''.join(b'\0'+pixels[y*w*4:(y+1)*w*4] for y in range(h))
    png=b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',w,h,8,6,0,0,0))+chunk(b'IDAT',zlib.compress(raw))+chunk(b'IEND',b'')
    destination.parent.mkdir(parents=True,exist_ok=True)
    destination.write_bytes(png)
    print('Converted original iPad icon:',destination.name,w,h)

def delta_cmap(table,font):
    segments=[]
    for cp,glyph in sorted(table.cmap.items()):
        if cp>=65535: continue
        delta=(font.getGlyphID(glyph)-cp)&65535
        if segments and segments[-1][1]+1==cp and segments[-1][2]==delta:
            segments[-1][1]=cp
        else: segments.append([cp,cp,delta])
    segments.append([65535,65535,1])
    n=len(segments); power=1<<(n.bit_length()-1)
    pack=lambda values: struct.pack('>'+'H'*len(values),*values)
    assert 16+8*n<65536
    return (pack([4,16+8*n,table.language,2*n,2*power,power.bit_length()-1,2*n-2*power])
            +pack([s[1] for s in segments])+b'\0\0'+pack([s[0] for s in segments])
            +pack([s[2] for s in segments])+bytes(n*2))

def normalize_font(path):
    f=TTFont(path); before=dict(f.getBestCmap()); tables=f['cmap'].tables
    offset=4+8*len(tables); records=b''; payload=b''
    for t in tables:
        data=delta_cmap(t,f) if t.format==4 else t.compile(f)
        records+=struct.pack('>HHI',t.platformID,t.platEncID,offset)
        payload+=data;offset+=len(data)
    # Preserve outlines and every non-cmap table byte-for-byte. Recompiling CFF
    # here is unnecessary and can alter subroutine encodings in fontTools.
    original=path.read_bytes()
    table_bytes={tag:f.reader[tag] for tag in f.reader.keys()}
    table_bytes['cmap']=struct.pack('>HH',0,len(tables))+records+payload
    head=bytearray(table_bytes['head']);head[8:12]=bytes(4);table_bytes['head']=bytes(head)
    count=len(table_bytes);power=1<<(count.bit_length()-1)
    result=bytearray(original[:4]+struct.pack('>HHHH',count,16*power,power.bit_length()-1,16*count-16*power))
    result+=bytes(16*count);head_offset=None
    checksum=lambda b: sum(struct.unpack('>'+'I'*((len(b)+3)//4),b+bytes((-len(b))%4)))&0xffffffff
    for i,(tag,b) in enumerate(sorted(table_bytes.items())):
        off=len(result)
        result[12+16*i:28+16*i]=struct.pack('>4sIII',tag.encode(),checksum(b),off,len(b))
        result+=b+bytes((-len(b))%4)
        if tag=='head':head_offset=off
    struct.pack_into('>I',result,head_offset+8,(0xb1b0afba-checksum(bytes(result)))&0xffffffff)
    path.write_bytes(result)
    assert TTFont(path).getBestCmap()==before, 'Mapping changed during normalization'
    print('Normalized format-4, preserving mappings:',path.name,len(before))

if __name__=='__main__':
    with zipfile.ZipFile(ROOT.parent/'SPYmouseHD 1.1.1.ipa') as z:
        convert_icon(z.read('Payload/SpyMouseHD.app/Icon-72@2x.png'),ROOT/'android/app/src/main/res/mipmap-nodpi/spymouse.png')
        convert_icon(z.read('Payload/SpyMouseHD.app/Icon-72@2x.png'),ROOT/'android/app/src/main/res/mipmap-nodpi/spymouse_original.png')
        convert_icon(z.read('Payload/SpyMouseHD.app/land_origin_logo.png'),ROOT/'android/app/src/main/res/drawable-nodpi/spymouse_origin.png')
    for weight in ['Regular','Bold']:
        normalize_font(ROOT/f'touchHLE_fonts/NotoSansCJKsc-{weight}.otf')
