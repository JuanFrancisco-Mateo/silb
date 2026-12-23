#!/usr/bin/env bash
# publish-doc.sh — lleva la documentacion de Silb al clon publico y la sanea
# para la web (GitHub Pages). Se lanza desde el arbol de trabajo:
#
#   bash scripts/publish-doc.sh            # copia y sanea en el clon
#   bash scripts/publish-doc.sh --en-seco  # no escribe: ensena el diff
#   bash scripts/publish-doc.sh --clon <carpeta>
#
# Lee del arbol de trabajo (este repo) y escribe SOLO en el clon publico
# (por defecto C:/dev/silb-docs, o la variable SILB_DOCS_CLON). No commitea ni
# hace push: eso lo revisa y lo firma quien publica.
#
# Que copia: codigo, empaquetado y docs (RUTAS, abajo). No copia `tickets/`
# (es cuaderno interno) ni borra ficheros del clon que no esten aqui (el
# workflow de CI, por ejemplo).
#
# Saneado de los .md (los comentarios del codigo no se tocan):
#   - §6.7 -> [apartado 6.7](DOC.html#ancla) si ese apartado existe en su
#     documento; si no se encuentra, queda como texto: "apartado 6.7"
#   - fuera los ids de ticket (t_xxxxxxxx) y los "commit `abc1234`"
#   - tipografia llana: comillas dobles, guion simple y tres puntos (lo que va
#     entre comillas invertidas no se toca: son textos de la app)
#   - comprueba que cada enlace .html#ancla apunta a un apartado que existe
# Si queda alguna marca de seccion, algun id de ticket o algun enlace roto,
# falla sin escribir nada y dice donde.
#
# --en-seco: no toca el clon; imprime el diff de la documentacion.
set -euo pipefail

# Ruta nativa (C:/...) aunque se llame desde git-bash, que da /c/...
nativo() { (cd "$1" && { pwd -W 2>/dev/null || pwd; }); }

REPO="$(nativo "$(dirname "${BASH_SOURCE[0]}")/..")"
CLON="${SILB_DOCS_CLON:-C:/dev/silb-docs}"
EN_SECO=0

while [ $# -gt 0 ]; do
  case "$1" in
    --en-seco|--dry-run) EN_SECO=1 ;;
    --clon) CLON="${2:?falta la carpeta del clon}"; shift ;;
    -h|--help) awk 'NR>1 && /^#/ {sub(/^# ?/, ""); print; next} NR>1 {exit}' "$0"; exit 0 ;;
    *) echo "opcion desconocida: $1 (usa --help)" >&2; exit 2 ;;
  esac
  shift
done

[ -f "$REPO/Cargo.toml" ] || { echo "no encuentro el repo en $REPO" >&2; exit 2; }
[ -d "$CLON" ] || { echo "no existe el clon $CLON (usa --clon)" >&2; exit 2; }
CLON="$(nativo "$CLON")"
git -C "$CLON" rev-parse --git-dir >/dev/null 2>&1 || {
  echo "el clon $CLON no es un repo git (usa --clon)" >&2; exit 2; }
if [ "$EN_SECO" = 0 ] && [ -n "$(git -C "$CLON" status --porcelain)" ]; then
  echo "el clon $CLON tiene cambios sin commitear; dejalo limpio antes" >&2; exit 2
fi

# Python: en Windows puede no estar `python3`, y `python` a veces es el aviso
# de la Microsoft Store. Se prueba en orden y se usa el primero que responda.
PY=""
for c in python3 python py; do
  if command -v "$c" >/dev/null 2>&1 && "$c" -c "import sys" >/dev/null 2>&1; then
    PY="$c"; break
  fi
done
[ -n "$PY" ] || { echo "hace falta Python 3 en el PATH" >&2; exit 2; }

"$PY" - "$REPO" "$CLON" "$EN_SECO" <<'PY'
import difflib, posixpath, re, subprocess, sys
from pathlib import Path

repo, clon, en_seco = Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3] == "1"

# Que se publica: codigo, empaquetado y docs. `tickets/` y `target*/` no.
RUTAS = [".github", ".gitignore", "AGENTS.md", "assets", "build.rs", "Cargo.lock",
         "Cargo.toml", "CHANGELOG.md", "CONTRIBUTING.md", "design", "docs", "LICENSE",
         "packaging", "README.md", "rust-toolchain.toml", "scripts", "SECURITY.md",
         "src", "vendor"]

ID = r"t_[0-9a-f]{8}"
HASH = r"`[0-9a-f]{7,40}`"
LISTA = r"commits?\s+" + HASH + r"(?:\s*,\s*" + HASH + r")*"
ENC = re.compile(r"^(#{1,6})\s+(.*?)\s*$")
NUM = re.compile(r"^(\d+(?:\.\d+)*)\.?\s")
REF = re.compile(r"§(\d+(?:\.\d+)*|[^\W\d_][\w-]*)")
SUELTO = re.compile(r"§[ \t]+")


def slug(texto):
    """Ancla que pone GitHub Pages a una cabecera: minusculas, sin signos,
    espacios como guion y los acentos tal cual."""
    return "".join(c for c in texto.lower() if c in " -_" or c.isalnum()).replace(" ", "-")


def quitar_ids(t):
    t = re.sub(r"\(\s*" + ID, "(", t)
    t = re.sub(r"\b" + ID + r"\s*[,;]\s*", "", t)
    t = re.sub(r"\b" + ID + r"\s*", "", t)
    return re.sub(r"\s+en\s*\)", ")", t)


def quitar_commits(t):
    t = re.sub(r"[ \t]*\(\s*" + LISTA + r"\s*\)", "", t)
    t = re.sub(r"\ben el " + LISTA + r"\s*", "", t)
    t = re.sub(r"\b" + LISTA + r"\.\s*", "", t)
    return re.sub(r"\b" + LISTA + r"\s*", "", t)


def limpiar(t):
    # Solo los signos que quedan sueltos al quitar un id o un hash; el resto
    # del texto (sangria de listas, tablas) no se toca.
    t = re.sub(r"[ \t]+([:.,;)])", r"\1", t)
    t = re.sub(r"\(\s*,\s*", "(", t)
    t = re.sub(r",\s*\)", ")", t)
    t = re.sub(r"\(\s*\)", "", t)
    return re.sub(r"^ (?=\S)", "", t)


def tipografia_llana(linea):
    """Comillas angulares, rayas y puntos suspensivos, como en la web: comillas
    dobles, guion simple y tres puntos. Lo que va entre comillas invertidas (los
    textos de la app) no se toca."""
    trozos, i = [], 0
    for m in re.finditer(r"`[^`]*`", linea):
        trozos.append((linea[i:m.start()], True))
        trozos.append((m.group(0), False))
        i = m.end()
    trozos.append((linea[i:], True))
    return "".join(t if not libre else
                   t.replace("\u00ab", '"').replace("\u00bb", '"')
                    .replace("\u2014", "-").replace("\u2013", "-")
                    .replace("\u2026", "...")
                   for t, libre in trozos)


def mapa_de_cabeceras(t):
    """numero de apartado (o su primera palabra) -> ancla del documento."""
    mapa, en_codigo = {}, False
    for linea in t.split("\n"):
        if linea.lstrip().startswith("```") or linea.lstrip().startswith("~~~"):
            en_codigo = not en_codigo
            continue
        m = None if en_codigo else ENC.match(linea)
        if not m:
            continue
        texto = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", m.group(2)).replace("`", "")
        s = slug(texto)
        n = NUM.match(texto)
        if n:
            mapa.setdefault(n.group(1), s)
        w = re.match(r"([^\W\d_]+)", texto)
        if w:
            mapa.setdefault("w:" + w.group(1).lower(), s)
    return mapa


def clave_doc(f):
    """docs/ALGO.md -> ALGO.md (ruta dentro de docs/); None si no esta en docs/."""
    return f[5:] if f.startswith("docs/") else None


def resolver_md(doc, mencion, docs):
    """'EMPAQUETADO.md' o 'docs/EMPAQUETADO.md' -> 'docs/EMPAQUETADO.md'."""
    m = mencion[5:] if mencion.startswith("docs/") else mencion
    for cand in (posixpath.normpath(posixpath.join(posixpath.dirname(clave_doc(doc) or ""), m)), m):
        if "docs/" + cand in docs:
            return "docs/" + cand
    return None


def enlazar(doc, ref, linea, pos, previa, n, mapas, docs):
    """Texto que sustituye a '§ref' (o None si no se puede resolver)."""
    md = r"([A-Za-z0-9_./-]+\.md)"
    antes = [x.group(1) for x in re.finditer(md, linea[:pos])]
    todas = [x.group(1) for x in re.finditer(md, linea)]
    candidatos = [antes[-1] if antes else None, todas[0] if todas else None]
    if not antes and not todas and not linea[:pos].strip():
        # La linea empieza por el §: el documento citado viene de la anterior.
        previas = [x.group(1) for x in re.finditer(md, previa)]
        candidatos.append(previas[-1] if previas else None)
    destino = doc
    for mencion in candidatos:
        if mencion:
            r = resolver_md(doc, mencion, docs)
            if r:
                destino = r
                break
    clave = ref if ref[0].isdigit() else "w:" + ref.lower()
    s = mapas[destino].get(clave)
    if s:
        if destino == doc:
            rel = posixpath.basename(clave_doc(doc) or doc)
        else:
            rel = posixpath.relpath(clave_doc(destino), posixpath.dirname(clave_doc(doc) or ""))
        return "[apartado %s](%s#%s)" % (ref, rel[:-3] + ".html", s)
    if ref[0].isdigit():
        # Apartado de un texto de fuera (p. ej. la EULA de NVIDIA): queda como
        # texto, y se avisa para que quien publica mire si la referencia vale.
        avisos.append("%s:%d: §%s sin apartado en %s; queda como texto"
                      % (doc, n, ref, destino))
        return "apartado " + ref
    return None                            # no resuelto: se queda el § y falla la puerta


# 1. Ficheros que se publicarian.
ls = subprocess.run(["git", "-C", str(repo), "ls-files", "-z", "--cached", "--others",
                     "--exclude-standard", "--"] + RUTAS, capture_output=True, check=True)
ficheros = sorted(p for p in ls.stdout.decode("utf-8").split("\0") if p)
docs = {f for f in ficheros if f.startswith("docs/")}
mds = [f for f in ficheros if f.lower().endswith(".md")]

# 2. Saneado sin enlaces: ids de ticket, hashes de commit y tipografia llana
#    (linea a linea, para no juntar lineas ni tocar la sangria de listas y
#    tablas, y sin tocar los bloques de codigo).
texto = {}
for f in mds:
    t = (repo / f).read_text(encoding="utf-8").replace("\r\n", "\n")
    en_codigo, salida = False, []
    for l in t.split("\n"):
        if l.lstrip().startswith(("```", "~~~")):
            en_codigo = not en_codigo
        elif not en_codigo:
            l = tipografia_llana(limpiar(quitar_commits(quitar_ids(l))))
        salida.append(l)
    texto[f] = "\n".join(salida)
mapas = {f: mapa_de_cabeceras(texto[f]) for f in mds}

# 3. Marcas de seccion: enlace al apartado (o "apartado N" si es de otro texto).
avisos = []
for f in mds:
    salida = []
    previa = ""
    for n, linea in enumerate(texto[f].split("\n"), 1):
        if "§" in linea:
            linea = SUELTO.sub("", linea)            # "§ hotkey" -> "hotkey"

            def rep(m):
                r = enlazar(f, m.group(1), linea, m.start(), previa, n, mapas, docs)
                return m.group(0) if r is None else r
            linea = REF.sub(rep, linea)
        salida.append(linea)
        previa = linea
    texto[f] = "\n".join(salida)

# 4. Puerta: sin §, sin ids de ticket y con todos los enlaces .html#ancla vivos.
errores = []
for f in mds:
    for i, l in enumerate(texto[f].split("\n"), 1):
        if "§" in l:
            errores.append("%s:%d: queda un § sin sanear: %s" % (f, i, l.strip()[:90]))
        if re.search(r"\b" + ID + r"\b", l):
            errores.append("%s:%d: queda un id de ticket" % (f, i))
        if re.search(r"[A-Za-z]:[/\\](?:Users|AI)[/\\]|/home/juanfri\b", l):
            errores.append("%s:%d: ruta o usuario personal: %s" % (f, i, l.strip()[:90]))
    for m in re.finditer(r"\]\(([^)#\s]+)\.html(?:#([^)\s]+))?\)", texto[f]):
        destino = posixpath.normpath(posixpath.join(posixpath.dirname(clave_doc(f) or ""),
                                                    m.group(1) + ".md"))
        if "docs/" + destino not in docs:
            errores.append("%s: enlace .html a un documento que no se publica: %s"
                           % (f, m.group(1) + ".html"))
        elif m.group(2):
            anclas = set(mapas["docs/" + destino].values())
            if m.group(2) not in anclas:
                errores.append("%s: enlace .html#%s sin apartado en %s"
                               % (f, m.group(2), destino))
if errores:
    print("\n".join(errores), file=sys.stderr)
    print("publish-doc: %d problema(s); no se ha escrito nada" % len(errores), file=sys.stderr)
    sys.exit(1)
for a in avisos:
    print("aviso: " + a, file=sys.stderr)

# 5. Que cambia en el clon y, si no es en seco, escribirlo.
copiar, ensenar, iguales = [], [], 0
for f in ficheros:
    origen = repo / f
    destino = clon / f
    if f in texto:
        nuevo = texto[f].encode("utf-8")
    else:
        nuevo = origen.read_bytes()
    viejo = destino.read_bytes() if destino.exists() else None
    if viejo is not None:
        viejo_txt = viejo.replace(b"\r\n", b"\n")
        if viejo_txt == nuevo.replace(b"\r\n", b"\n"):
            iguales += 1
            continue
    if f in texto and viejo is not None:
        ensenar.append((f, viejo, texto[f]))            # doc que ya estaba: diff
    elif f in texto:
        copiar.append((f, "nuevo (%d lineas)" % (texto[f].count("\n") + 1)))
    else:
        copiar.append((f, "cambia" if viejo is not None else "nuevo"))
    if not en_seco:
        destino.parent.mkdir(parents=True, exist_ok=True)
        destino.write_bytes(nuevo)

print("publish-doc: %s -> %s%s" % (repo, clon, "  (en seco: no se escribe nada)" if en_seco else ""))
print("%d ficheros iguales; %d de codigo/empaquetado, %d docs que %s" % (
    iguales, len(copiar), len(ensenar), "cambiarian" if en_seco else "cambian"))
for f, estado in copiar:
    print("  %-16s %s" % (estado, f))
for f, viejo, nuevo in ensenar:
    viejo_txt = viejo.decode("utf-8", "replace").replace("\r\n", "\n")
    for l in difflib.unified_diff(viejo_txt.split("\n"),
                                  nuevo.split("\n"), lineterm="", n=1,
                                  fromfile="clon/" + f, tofile="saneado/" + f):
        print(l)
if en_seco:
    print("\nsin escribir: repite sin --en-seco para copiarlo al clon")
else:
    print("\nescrito. Revisa `git -C %s diff` y commitea a mano." % clon)
PY
