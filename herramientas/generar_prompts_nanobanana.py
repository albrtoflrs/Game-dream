import re, sys
src = open(sys.argv[1], encoding='utf-8').read()
lines = src.split('\n')

# --- estilos ---
def block_after(marker):
    i = src.index(marker)
    a = src.index('```', i) + 3
    a = src.index('\n', a) + 1
    b = src.index('```', a)
    return ' '.join(src[a:b].split())
EST = {k: block_after(f'**[{k}]**') for k in ['ESTILO-ESCENA','ESTILO-HOJA','ESTILO-3D','ESTILO-OBJETO']}
TEX = "seamless tileable texture, flat top-down orthographic view, even flat lighting, no shadows, no perspective, clean, high detail"
ANOM = "the same scene but subtly wrong: the room is slightly longer than it should be, one object duplicated, a door that was not there before, a distant figure standing perfectly still"

def fin(p):
    p = ' '.join(p.split())
    ar = None
    m = re.search(r'\s*--ar (\d+:\d+)', p)
    if m: ar = m.group(1); p = p[:m.start()] + p[m.end():]
    p = p.replace(' --tile', '')
    for k, v in EST.items(): p = p.replace(f'[{k}]', v)
    p = p.strip().rstrip(',').strip()
    if ar: p += f'. Aspect ratio {ar}.'
    return p, ar

items = []  # (archivo, prompt, ar, nota)
def add(name, prompt, nota=''):
    p, ar = fin(prompt); items.append((name, p, ar, nota))

# --- bloques de código con nombre de archivo antes ---
fname_re = re.compile(r'([A-Z]\d{2}-[a-z0-9-]+\.png)')
i = 0; last = None
while i < len(lines):
    l = lines[i]
    if l.startswith('```'):
        j = i + 1
        while not lines[j].startswith('```'): j += 1
        body = ' '.join(lines[i+1:j])
        if '--ar' in body and last and '[ESTILO' in body or ('--ar' in body and last):
            items.append(('__code__', body, last, ''))
        last = None; i = j + 1; continue
    m = fname_re.search(l)
    if m and ('Archivo' in l or l.startswith('**')): last = m.group(1)
    i += 1
code = {n: b for (k, b, n, _x) in items if k == '__code__'}
items = []

# creature/other code blocks without explicit filename precede by heading: map by keyword
def code_containing(s):
    for blk in re.findall(r'```\n(.*?)```', src, re.S):
        if s in blk and '--ar' in blk: return ' '.join(blk.split())
    raise KeyError(s)

def table_rows(prefix_re):
    out = []
    for l in lines:
        if re.match(prefix_re, l):
            cells = [c.strip() for c in l.strip().strip('|').split('|')]
            out.append(cells)
    return out
def bt(s):
    m = re.findall(r'`([^`]+)`', s); return m[-1] if m else s

T = {}
# Tanda 1
T[1] = []
for n in ['S01-estilo-maestra.png','S02-estilo-repeticion.png','S03-estilo-geometria.png']:
    T[1].append((n, code[n], ''))
for n in ['P01-adrian-hoja.png','P01-adrian-cara.png','P01-adrian-3d.png','P01-adrian-escena.png',
          'P04-inquilino-hoja.png','P04-inquilino-cara.png','P04-inquilino-3d.png','P04-inquilino-escena.png']:
    T[1].append((n, code[n], ''))

# Tanda 2: entornos
T[2] = []
for c in table_rows(r'\| \*\*E\d\d\*\*'):
    cod = re.search(r'E\d\d', c[0]).group(0)
    star = '★' in c[0]
    lugar = c[1].split('(')[0].strip().lower()
    slug = {'E01':'consulta','E02':'exterior','E03':'pasillo','E04':'salon','E05':'piscina','E06':'cocina',
            'E07':'dormitorio-nino','E08':'estudio','E09':'escalera','E10':'barrio'}[cod]
    base = bt(c[2])
    T[2].append((f'{cod}-{slug}.png', base + ', [ESTILO-ESCENA] --ar 16:9', c[1]))
    if star:
        T[2].append((f'{cod}-{slug}-anomalia.png', base + ', ' + ANOM + ', [ESTILO-ESCENA] --ar 16:9',
                     'Mejor: en la misma conversación, después de la imagen anterior, pide "Now show the same scene but subtly wrong: ..." (ver el apartado de consistencia).'))
det_start = src.index('**Detalles adicionales**')
dets = re.findall(r'^- `([^`]+)`', src[det_start:src.index('## 6.', det_start)], re.M)
for k, d in enumerate(dets, 1):
    T[2].append((f'E11-detalle-0{k}.png', d + ', [ESTILO-ESCENA] --ar 1:1', ''))

# Tanda 3: personajes y criaturas
T[3] = []
for n in ['P02-elias-hoja.png','P02-elias-cara.png']: T[3].append((n, code[n], ''))
T[3].append(('P02-elias-3d.png', "Elías Ferrer, pale very thin 27-year-old Hispanic man, short carefully combed black hair, large dark gentle eyes, clean-shaven, checkered shirt buttoned to the top tucked into beige trousers, plastic hospital wristband, clean white sneakers, standing in A-pose with arms 45 degrees away from the body, neutral expression, [ESTILO-3D] --ar 3:4", ''))
for n in ['P03-elias-nino-hoja.png','P03-elias-nino-escena.png','P05-marta-hoja.png','P06-ramon-hoja.png']:
    T[3].append((n, code[n], ''))
c01 = code_containing('"The Residents"'); c02 = code_containing('"The Repeated"')
c03 = code_containing('"The Hostess"');   c04 = code_containing('"The Architect"')
T[3] += [
 ('C01-residentes-hoja.png', c01, ''),
 ('C01-residentes-3d.png', "A single uncanny human-sized figure dressed in neat late 1990s casual clothes, beige sweater and grey trousers, smooth seamless matte skin like a mannequin, no fingernails, no eyebrows, featureless face with only a soft suggestion of a nose and closed eyelids, standing in A-pose with arms slightly away from the body, [ESTILO-3D] --ar 3:4", ''),
 ('C01-residentes-escena.png', "Several uncanny featureless mannequin-like people in neat late 1990s clothes standing perfectly still in a clean dark minimalist living room at night, each one frozen in a slightly different unnatural pose, all of them closer to the viewer than they should be, smooth matte skin, closed eyelids, one warm lamp, [ESTILO-ESCENA] --ar 16:9", ''),
 ('C02-repetidos-concepto.png', c02, ''),
 ('C02-repetidos-3d.png', "A single pale man in a white short-sleeve shirt, thin dark tie and grey trousers, calm blank face, neatly combed hair, standing in A-pose with arms slightly away from the body, [ESTILO-3D] --ar 3:4", ''),
 ('C03-anfitriona-hoja.png', c03, ''),
 ('C03-anfitriona-3d.png', "\"The Hostess\", a 2.4-meter-tall gaunt woman in an immaculate cream knit twin set, pearls and beige skirt, perfectly set immobile hairstyle, arms twice as long as normal, a perfect clean advertising smile twice as wide as a human smile, slightly too long neck, standing in A-pose with the long arms slightly away from the body, [ESTILO-3D] --ar 3:4", ''),
 ('C03-anfitriona-escena.png', "A 2.4-meter-tall woman in a cream twin set and pearls with arms twice as long as normal and an advertising smile twice as wide as a human smile, wiping an already spotless white kitchen counter in a minimalist late 1990s kitchen at night, her neck turned at a wrong angle to look at the viewer, cold under-cabinet light, [ESTILO-ESCENA] --ar 16:9", ''),
 ('C04-arquitecto-hoja.png', c04, ''),
 ('C04-arquitecto-3d.png', "\"The Architect\", a 4-meter-tall geometric humanoid with a perfectly straight body and limbs that bend only at exact 90 degree angles, smooth pale tracing-paper skin with thin blue blueprint lines, white shirt and creased grey trousers fused into the body, calm human face with thin rimless glasses, standing in A-pose, [ESTILO-3D] --ar 3:4", ''),
 ('C04-arquitecto-escena.png', "Boss fight scene in a large architect's studio at night, a 4-meter-tall geometric humanoid with limbs bent at exact right angles and blueprint lines moving on its pale skin, its rimless glasses projecting a grid of cold light across the walls, white scale models of the same house all around, the walls and floor of the room folding and rearranging like paper, a tall thin man in a navy suit in the foreground holding a glowing pocket watch, [ESTILO-ESCENA] --ar 16:9", ''),
]

# Tanda 4: objetos, texturas, UI
T[4] = []
for c in table_rows(r'\| O\d\d '):
    cod = c[0]; base = bt(c[3])
    slug = {'O01':'reloj','O02':'palo-golf','O03':'revolver','O04':'fragmento','O05':'caja-musica','O06':'contestador',
            'O07':'llave','O08':'walkie','O09':'retrato','O10':'metronomo','O11':'maqueta'}[cod]
    T[4].append((f'{cod}-{slug}-concepto.png', base + ', [ESTILO-OBJETO] --ar 1:1', c[1]))
    T[4].append((f'{cod}-{slug}-3d.png', 'a single ' + base + ', [ESTILO-3D] --ar 1:1', ''))
for c in table_rows(r'\| `T\d\d'):
    T[4].append((bt(c[0]), bt(c[1]) + ', ' + TEX + ' --ar 1:1', 'Textura: revisa que no haya marca de agua (ver notas).'))
for c in table_rows(r'\| `U\d\d'):
    T[4].append((bt(c[0]), bt(c[2]), ''))

titles = {1:'Tanda 1: estilo y protagonistas', 2:'Tanda 2: entornos', 3:'Tanda 3: personajes secundarios y criaturas', 4:'Tanda 4: objetos, texturas e interfaz'}
out = []
for t in range(1,5):
    out.append(f'\n---\n\n## {titles[t]}\n')
    for n, p, nota in T[t]:
        pp, ar = fin(p)
        assert '[ESTILO' not in pp and '--' not in pp, (n, pp)
        out.append(f'### `{n}`' + (f' · formato {ar}' if ar else ''))
        if nota and not nota.startswith('Mejor') and not nota.startswith('Textura'): out.append(f'*{nota}*\n')
        elif nota: out.append(f'> {nota}\n')
        out.append('```\n' + pp + '\n```\n')
print('\n'.join(out))
print(sum(len(v) for v in T.values()), 'prompts', file=sys.stderr)
