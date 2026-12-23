# Firma de código - decisión (E5)

Estado: hecho (14/12/2026) · ticket `05-E5` · id kanban ``.

Este documento decide si Silb paga por firmar sus binarios y con qué opción.
No compra nada, no toca `packaging/silb.iss` ni el código: deja la decisión
tomada, los números y el plan exacto para el día que se active.

## La respuesta en una línea

**Sí, firmar, pero no con EV: Azure Artifact Signing Basic (119,88 $/año) si hay
empresa, IV de SSL.com (309 $/año) si no.**

Motivo: es lo más barato que da identidad validada sin USB y, desde 2024,
ninguna firma quita el aviso de SmartScreen el primer día: lo que se compra es
identidad y reputación, no un atajo.

---

## 1. El problema, con lo que dice Microsoft

SmartScreen decide en dos pasos: mira **quién firma** y mira **ese fichero en
concreto** (su hash). Un binario recién compilado, aunque esté firmado, puede
enseñar el aviso hasta que su hash acumula descargas limpias. Microsoft lo dice
en su guía para desarrolladores
([SmartScreen reputation](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation),
actualizada el 17/08/2026):

| Tipo de firma | Qué pasa en la primera descarga |
|---|---|
| Microsoft Store | Sin aviso: Microsoft vuelve a firmar la app |
| Certificado OV o EV | Aviso de "no reconocido" hasta acumular reputación; **sale el nombre del editor** |
| Sin firma | "Windows protected your PC"; hay que pulsar "Más información → Ejecutar de todos modos" |
| Autofirmado | Igual que sin firma |

Y el dato que cambia la decisión:

> "EV certificates no longer bypass SmartScreen. [...] Paying a premium for EV
> solely to avoid SmartScreen warnings is no longer justified."
> - Microsoft, guía de SmartScreen (17/08/2026).

Es decir: **EV ya no es la bala de plata**. Lo fue hasta 2024; hoy OV y EV
acumulan reputación igual, y la propia Microsoft recomienda no pagar EV solo
por SmartScreen.

Consecuencias para Silb:

1. Sin firma, **cada versión empieza de cero**: la reputación no se hereda.
2. Con firma, la identidad del editor se mantiene entre versiones y la
   reputación puede pasar a los binarios nuevos firmados con el mismo
   certificado.
3. El aviso inicial no desaparece el día que se firma. Microsoft habla de
   "varias semanas y cientos de instalaciones limpias" para que un hash coja
   reputación. Ninguna opción compra eso.
4. La firma **sí** cambia lo que ve el usuario: en vez de "editor desconocido"
   sale el nombre validado, y el instalador queda íntegro y verificable.
5. En Windows 11, Smart App Control exige firma **y** reputación: puede
   bloquear un ejecutable desconocido aunque esté firmado. La firma ayuda, no
   lo resuelve todo.

Conclusión de este apartado: el objetivo realista no es "que no salga nunca el
aviso", sino "que Silb tenga una identidad estable y vaya ganando reputación".
Eso descarta pagar por EV y deja la decisión entre OV, IV (si no hay empresa) y
Azure (si la hay).

---

## 2. Las tres opciones, con precio de 2026 y fuente

Todos los precios son **de lista, en dólares, consultados el 14/12/2026**, sin
impuestos ni envío. Los vendedores pueden cambiarlos; la fecha y la URL quedan
en el apartado 8 para poder repetir la consulta.

### 2.1 Certificado OV (Organization Validated)

Valida una empresa y pone su nombre legal en el instalador.

| Concepto | Precio | Fuente |
|---|---:|---|
| OV de SSL.com, 1 año | 129 $/año | [SSL.com OV](https://www.ssl.com/products/software-integrity/code-signing/ov/) |
| OV de SSL.com, 5 años | 96,75 $/año | misma página |
| Token físico YubiKey | +379 $ (una vez) | misma página; la ficha de eSigner lo marca a 249 $: confirmar en el carrito |
| eSigner (firma en la nube, sin USB) | +15 $/mes (Tier 1: 240 firmas al mes) | [SSL.com eSigner](https://www.ssl.com/products/software-integrity/signing-service/) |
| OV de DigiCert | desde 696 $/año con token propio (840 $ con su token, 996 $ en su nube) | [DigiCert](https://www.digicert.com/signing/code-signing-certificates) |
| OV de Sectigo | desde 536,25 $/año comprando 5 años | [Sectigo](https://sectigo.com/ssl-certificates-tls/code-signing) |

**Coste real el primer año:**

- OV + eSigner: 129 + (15 × 12) = **309 $/año**.
- OV + YubiKey: 129 + 379 = **508 $ el primer año**; después 129 $/año si el CA
  reutiliza el token. Si obliga a uno nuevo cada año, suma otros 379 $.
- OV de DigiCert: **696-996 $/año** según dónde viva la clave; Sectigo, más.

**Requisitos:**

- Existencia legal de la empresa, documentos mercantiles, correo en el dominio
  de la empresa y llamada de confirmación a un teléfono verificado (Sectigo lo
  detalla en sus preguntas frecuentes).
- Validación estándar de 3-5 días hábiles; se puede pagar un extra por 2 días.
- La clave privada **no puede estar en un `.pfx`**: desde junio de 2023 la
  CA/B Forum exige token FIPS 140-2 nivel 2 o HSM en la nube. El token se
  conecta a la máquina que firma y pide PIN; en integración continua no se
  puede firmar sin eSigner o un HSM.
- Desde el **23/02/2026** un certificado de firma de código (OV, EV o IV) no
  puede durar más de **459 días** (unos 15 meses). Comprar "5 años" no da un
  certificado de 5 años: da una suscripción con reemisiones periódicas, y según
  el CA puede tocar token nuevo en cada una. Conviene confirmar si SSL.com
  reutiliza el YubiKey antes de pagar cinco años.

**Qué se lleva:** nombre de la empresa en el instalador, binarios firmados y
verificables, y reputación que se acumula con el tiempo. No sirve para firmar
controladores del kernel ni da acceso a Windows Hardware Dev Center.

**Lo que cuesta de verdad:** el token añade medio día de trámite y ata la firma
a un ordenador con USB (o a una suscripción de nube). Para un proyecto pequeño
es la parte más incómoda, más que el precio.

### 2.2 Certificado EV con token

Valida la empresa con más documentación y exige un token FIPS 140-2 nivel 2.
Su razón de existir es firmar controladores y entrar en el Partner Center de
Microsoft.

| Concepto | Precio | Fuente |
|---|---:|---|
| EV de SSL.com, 1 año | 349 $/año | [SSL.com EV](https://www.ssl.com/products/software-integrity/code-signing/ev/) |
| EV de SSL.com, 5 años | 149 $/año | misma página |
| Token | +379 $ (la propia ficha avisa de que un YubiKey puede no valer para EV: hay que pedir presupuesto de un token compatible) | misma página |
| EV + eSigner | 349 + 180 = **529 $/año** | [SSL.com eSigner](https://www.ssl.com/products/software-integrity/signing-service/) |
| EV de DigiCert | desde 972 $/año con token propio (1.116 $ con su token, 1.272 $ en su nube) | [DigiCert](https://www.digicert.com/signing/code-signing-certificates) |

**Coste real:** 728 $ el primer año con token (349 + 379) y 349 $/año después
si el token vale; si el CA obliga a token nuevo cada año, se va a 728 $/año.

**Requisitos:** los del OV más validación extendida, y token/HSM obligatorio.
La firma EV es la única aceptada para controladores de kernel y WHQL.

**Qué se lleva de más frente a OV:** nada en SmartScreen desde 2024; solo la
puerta de los controladores y del Partner Center. Silb es una app de usuario,
no un controlador: **no hay motivo para pagar EV**. Gastar 220 $/año más para
que el aviso siga saliendo sería el peor uso del dinero de todo este documento.

### 2.3 Azure Trusted Signing (desde 2026 se llama **Artifact Signing**)

Servicio de Microsoft: la clave vive en su HSM, no hay token y se firma con
`signtool.exe` desde la máquina de compilación.

| Concepto | Precio | Fuente |
|---|---:|---|
| Basic: 5.000 firmas/mes | **9,99 $/mes = 119,88 $/año** | [Azure Artifact Signing](https://azure.microsoft.com/en-us/pricing/details/artifact-signing/) y [API de precios](https://prices.azure.com/api/retail/prices?$filter=serviceName%20eq%20%27Trusted%20Signing%27) |
| Premium: 100.000 firmas/mes | 99,99 $/mes | misma API |
| Firma extra pasadas las 5.000 | 0,005 $/firma | misma API |

Los precios de la API llevan vigentes desde el 01/06/2024 y siguen así el
14/12/2026. El cambio de nombre es real: la página de precios y la
documentación ya dicen "Artifact Signing"; en la API de precios sigue
apareciendo "Trusted Signing".

**Requisitos** (documentación de Microsoft, actualizada el 20/11/2026):

- Suscripción de Azure **de pago**: no vale gratuita, de prueba ni patrocinada.
- Inquilino de Microsoft Entra y registrar el proveedor `Microsoft.CodeSigning`.
- Validación de identidad: **1-30 días hábiles**, con documentos mercantiles y
  correo del dominio. La hace Microsoft, no el CA.
- País: organizaciones de EE. UU., Canadá, Unión Europea (España entra), Reino
  Unido, Australia, Nueva Zelanda, Japón, Corea del Sur, Singapur, Suiza,
  Noruega e Israel. **Particulares solo de EE. UU. o Canadá.**
- Herramientas: `signtool.exe` del Windows SDK (mínimo 10.0.2261.755),.NET 8,
  la librería `Azure.CodeSigning.Dlib.dll` y un `metadata.json` con la cuenta y
  el perfil. En la máquina hay que autenticarse con Azure (CLI, identidad
  gestionada, etc.).
- El certificado que emite dura **3 días**. El sello de tiempo no es opcional:
  sin él, la firma deja de valer a los tres días. Microsoft recomienda su TSA:
  `http://timestamp.acs.microsoft.com`.

**Qué se lleva:** firma pública con el nombre validado, sin USB, automatizable
en el pipeline y con 5.000 firmas al mes (a cinco artefactos por release, son
1.000 releases). Lo que **no** se lleva: EV (Artifact Signing no emite
certificados EV) y reputación instantánea (se acumula igual que en OV).

---

## 3. Comparación

| | OV + eSigner | OV + token | EV + token | Azure Basic |
|---|---:|---:|---:|---:|
| Primer año | 309 $ | 508 $ | 728 $+ | **119,88 $** |
| Años siguientes | 309 $/año | 129 $/año | 349 $/año | 119,88 $/año |
| Coste a 3 años | 927 $ | 766 $* | 1.426 $+ | **359,64 $** |
| Hardware | Ninguno | USB + PIN | USB + PIN | Ninguno |
| Firma desde CI | Sí (API/CKA) | No | No (+eSigner) | Sí |
| Aviso el primer día | Sí | Sí | Sí | Sí |
| Reputación a largo plazo | Sí | Sí | Sí | Sí |
| Controladores / WHQL | No | No | Sí | No |
| Entidad legal | Sí | Sí | Sí | Sí (particular: solo EE. UU./Canadá) |
| Reemisión cada ≤459 días | Sí | Sí (token según CA) | Sí (token según CA) | No aplica (certificado de 3 días) |

La conclusión numérica es clara: **Azure Basic cuesta un 61 % menos que OV con
eSigner el primer año, un 76 % menos que OV con token y entre un 84 % y un 88 %
menos que EV**, y no obliga a comprar hardware ni a firmar a mano.

\* OV + token a 3 años supone que el CA reutiliza el YubiKey en las reemisiones;
si exige uno nuevo cada año, el total sube a 1.524 $.

---

## 4. Recomendación

> **Sí, firmar; no con EV.** Con entidad legal, **Azure Artifact Signing
> Basic (9,99 $/mes)** porque es lo más barato, no necesita token, se automatiza
> y Microsoft la señala como el camino recomendado fuera de la Store. **Sin
> entidad legal, Azure no vale** (solo valida particulares de EE. UU. y Canadá)
> y la opción real es un **IV de SSL.com** (309 $/año). En los dos casos, la
> primera descarga puede avisar: la firma compra identidad y reputación, no un
> atajo.

Por qué, en corto:

1. **EV queda descartado por datos, no por opinión.** Microsoft retiró la
   ventaja de SmartScreen en 2024 y lo dice por escrito. Silb no firma
   controladores. Pagar EV sería pagar por una función que no se usa.
2. **OV es válido pero más caro y más incómodo.** Con eSigner cuesta 309 $/año
   (2,6 veces Azure) y con token hay que firmar a mano cada release.
3. **Azure es el más barato si hay empresa.** 120 $/año, sin USB, y el mismo
   `signtool` que ya documenta el repo. Si no hay empresa, el equivalente es
   el IV (309 $/año).
4. **La reputación no se compra.** Con cualquiera de ellas, la primera
   descarga puede avisar. Lo que se compra es la identidad estable y la
   posibilidad de heredar reputación entre versiones.
5. **Lo que haría cambiar la decisión:** que Microsoft cierre Artifact Signing
   a nuevas cuentas, que la validación de la entidad falle, o que el proyecto
   necesite firmar controladores. En esos casos, el sustituto es OV + eSigner
   (o IV si no hay empresa).

### Si no hay empresa (el caso de un particular en España)

- Azure **no** vale: la validación de particular solo está en EE. UU. y Canadá.
- OV valida una empresa registrada; un particular sin sociedad no la obtiene
  en SSL.com.
- Pero sí hay dos caminos reales en SSL.com, ambos fuera de las tres opciones
  del ticket porque no son OV:
  - **IV** (*Individual Validated*): 129 $/año + 15 $/mes de eSigner =
    **309 $/año**. Muestra el nombre de la persona, firma igual y acumula
    reputación igual que un OV. Es la opción racional para un particular.
  - **EV Sole Proprietor**: 359 $/año, validado como persona física sin
    sociedad. Da lo mismo que un EV (controladores, Partner Center) y, como
    todo EV desde 2024, **ninguna ventaja de SmartScreen**. Para Silb no
    compensa.
- Si el proyecto se publica como "Whispr Open contributors", hay que tener
  claro que el certificado no puede llevar ese nombre: lleva el de la persona
  o el de la empresa validada. `AppPublisher` en `silb.iss` debería decir lo
  mismo que el certificado para no confundir.

---

## 5. Riesgos de la opción elegida (Azure Artifact Signing)

| Riesgo | Qué pasaría | Mitigación |
|---|---|---|
| **Validación de identidad** | Microsoft puede tardar 30 días hábiles o rechazar la documentación; si se rechaza varias veces hay que empezar de cero | Hacerla antes de anunciar la 1.0; tener OV/IV como plan B; no borrar la cuenta mientras se espera |
| **Certificado de 3 días** | Si se firma sin sello de tiempo, la firma caduca el fin de semana y Windows la marca como no válida | Poner `-tr http://timestamp.acs.microsoft.com -td SHA256` siempre; comprobar el sello en cada release; si la TSA falla, reintentar antes de publicar |
| **Dependencia de Microsoft** | El servicio ya cambió de nombre (Trusted Signing → Artifact Signing); puede cambiar de precio, de requisitos o suspender cuentas | Aislar la firma en un script; guardar la orden de firma documentada; OV sigue siendo un sustituto posible |
| **Coste fijo** | Se paga 9,99 $/mes aunque no haya releases ese mes; la cuota es por cuenta | Asumirlo: son 120 $/año; con 5.000 firmas/mes no hay sorpresa por volumen |
| **Herramientas** | `signtool` viejo, falta.NET 8, `metadata.json` con la región equivocada → error 403 o `SignerSign failed` | Fijar la versión del SDK en el documento de release; validar el endpoint; probar la firma en seco antes de la release |
| **Reputación** | El primer instalador firmado seguirá avisando; alguien puede pensar que "no ha servido" | Avisar de que el aviso se va con las descargas; firmar todas las versiones con la misma identidad; no cambiar de CA |
| **Nombre del editor** | El certificado lleva el nombre legal, no "Whispr Open contributors" | Decidir el nombre antes de validar; no cambiarlo después, porque la reputación va atada a él |
| **Abuso** | Firmar algo que Windows considere no deseado puede suspender la cuenta o revocar el certificado | No firmar binarios de terceros ni pruebas; solo los artefactos de la release |

Riesgo residual que no se puede mitigar: **la primera descarga de cada versión
puede avisar igualmente**. La firma no es un interruptor; es una inversión a
meses.

**Si la opción acaba siendo un IV de SSL.com** (sin empresa), los riesgos son
más pequeños y distintos: la validación es con documento de identidad y suele
tardar minutos u horas, no semanas; el token/eSigner se gestiona igual que en
un OV; el instalador muestra el **nombre de la persona**, no el del proyecto; y
la falta de reputación inicial es idéntica. El riesgo real es de imagen: un
particular firmando "Whispr Open" puede confundir si `AppPublisher` no coincide
con el nombre del certificado.

---

## 6. Qué cambia en el pipeline de Inno

Hoy `packaging/silb.iss` no tiene `SignTool` ni `SignedUninstaller`, y
`packaging/build-installers.sh` calcula los SHA-256 de los artefactos. Cuando
se active la firma hay que cambiar **el orden**, no solo añadir un comando.

### 6.1 La regla de oro

**Se firma primero lo de dentro y se calcula el hash después.** Firmar cambia
los bytes del fichero; si se firma después de hashear, el SHA-256 que lleva
incrustado el instalador online ya no cuadra y la descarga se rechaza.

Orden correcto:

```
compilar los tres exes
      ↓
firmar silb-cpu.exe, silb-vulkan.exe y silb-cuda.exe
      ↓
compilar el runtime (si toca), firmarlo y hashearlo
      ↓
compilar el pack, firmarlo y hashearlo
      ↓
copiar los exes sueltos (ya firmados) y hashearlos
      ↓
compilar el instalador normal (Inno lo firma al salir)
      ↓
compilar el instalador online (Inno lo firma al salir)
      ↓
verificar todas las firmas y publicar
```

Los cinco artefactos de la release son: instalador normal, instalador online,
pack CUDA, exe CPU suelto y exe Vulkan suelto. El runtime CUDA es un asset fijo
que se firma una vez y se reutiliza.

### 6.2 Cambios en `packaging/silb.iss`

Solo dos directivas en `[Setup]` (borrador; este ticket no las aplica):

```ini
; El nombre "silb" se define al compilar con -S o en Tools > Configure Sign Tools.
SignTool=silb
; Por defecto ya es yes cuando hay SignTool; se deja explícito para que se lea.
SignedUninstaller=yes
```

Con eso Inno firma **el setup, el desinstalador y las copias temporales que el
setup hace de sí mismo**. Esto último importa: si se firma el setup a mano
después de compilar, esas copias temporales quedan sin firma y un antivirus con
reglas estrictas puede bloquearlas. Por eso la firma va dentro de Inno, no solo
al final.

Como el pack CUDA y el runtime también se compilan con `ISCC`, la misma
directiva los firma al salir. Por eso en `build-installers.sh` el `sha256sum`
va **siempre después** de `ISCC` (o del `firmar` de refuerzo), nunca antes: el
hash tiene que ser el del fichero ya firmado.

Inno también permite firmar los ficheros de `[Files]` con los flags `sign` o
`signonce`. En este repo **no conviene**: los tres exes se publican también
sueltos y se hashean en `build-installers.sh`; si Inno los firma al comprimir,
el hash de los sueltos se queda viejo. Se firman antes con `signtool` y en el
`.iss` solo se firma el setup y el desinstalador.

### 6.3 Comando de compilación con Inno

El nombre `silb` se define en la línea de comandos de `ISCC`:

```cmd
:: OV/EV con token o eSigner (certificado en el almacén de Windows)
ISCC.exe /Q "/Ssilb=signtool.exe sign /fd sha256 /tr http://timestamp.digicert.com /td sha256 /d Silb $f" packaging\silb.iss

:: Azure Artifact Signing (sin token)
ISCC.exe /Q "/Ssilb=signtool.exe sign /v /fd SHA256 /tr http://timestamp.acs.microsoft.com /td SHA256 /dlib C:\tools\artifact-signing\bin\x64\Azure.CodeSigning.Dlib.dll /dmdf C:\tools\artifact-signing\metadata.json $f" packaging\silb.iss
```

`$f` lo sustituye Inno por el fichero que toca firmar. El nombre del sign tool
no puede llevar espacios ni `=`.

### 6.4 Cambios en `packaging/build-installers.sh`

Al principio, una función que firma solo si hace falta (el runtime se reutiliza
entre versiones y no hay que volver a firmarlo). El sello de tiempo cambia
según la opción: DigiCert para OV/EV, Microsoft para Azure.

```bash
# OV/EV con token o eSigner
TS=http://timestamp.digicert.com
SIGN=(signtool.exe sign /fd sha256 /tr "$TS" /td sha256 /d Silb)

# Azure Artifact Signing: misma línea más estos dos argumentos
# SIGN+=(/dlib "$DLIB" /dmdf "$META")

firmar() {
  for f in "$@"; do
    if signtool.exe verify /pa "$f" >/dev/null 2>&1; then
      echo "==> ya firmado: $f"
    else
      "${SIGN[@]}" "$f"
    fi
  done
}
```

Y las llamadas en el orden del apartado 6.1:

```bash
firmar packaging/build/silb-cpu.exe \
       packaging/build/silb-vulkan.exe \
       packaging/build/silb-cuda.exe

# runtime: la propia función salta el que ya esté firmado (se reutiliza)
firmar "$RT"
sha256sum "$RT" > "$RT.sha256"

# pack: se firma antes de hashearlo
firmar "$OUT/$PACK"
sha256sum "$OUT/$PACK" > "$OUT/$PACK.sha256"

# los exes sueltos ya vienen firmados de arriba
sha256sum "$OUT/silb-cpu-$VERSION.exe" > "$OUT/silb-cpu-$VERSION.exe.sha256"
sha256sum "$OUT/silb-vulkan-$VERSION.exe" > "$OUT/silb-vulkan-$VERSION.exe.sha256"

# los dos instaladores los firma Inno con SignTool
```

Notas:

- `signtool.exe` vive en el Windows SDK. En Git Bash hay que añadir su carpeta
  al `PATH` o usar la ruta completa; el resto de comandos del script no cambian.
- La firma añade unos pocos KB a cada `.exe`; las tablas de tamaños de
  `EMPAQUETADO.md` se moverán un poco, no es un problema.
- `vendor\llama\llama-server.exe` y sus DLL no se descargan sueltas: salen del
  setup, sin marca de "descargado de internet", así que SmartScreen no las
  mira. Firmarlas es opcional; si se hace, que sea antes de compilar el setup.
- Si algún día el setup engorda (el runtime de 421 MB es el caso claro), Inno
  recomienda `DiskSpanning=yes` y `DiskSliceSize=max` para que Windows no
  verifique la firma contra todos los datos al arrancar. Con 21 MB no hace
  falta.

### 6.5 Comando para OV/EV con token

El certificado está en el almacén del usuario, en la máquina con el USB:

```cmd
signtool.exe sign /sha1 <huella del certificado> /fd sha256 ^
  /tr http://timestamp.digicert.com /td sha256 /d "Silb" archivo.exe
```

Hay que sustituir `<huella>` por la del certificado. Con eSigner, en vez del
token se usa su adaptador (CKA) y el mismo `signtool`; con Azure, el comando del
apartado 6.3. La huella **no** va al repo: se pasa por variable de entorno o se
lee del almacén.

### 6.6 Verificación antes de publicar

```cmd
:: Firma válida y sello de tiempo en cada artefacto
signtool.exe verify /pa /all packaging\Output\*.exe

:: Detalle legible (Estado, certificado y sello)
powershell -NoProfile -Command ^
  "Get-AuthenticodeSignature packaging\Output\silb-1.0.0-setup.exe | Format-List Status,SignerCertificate,TimeStamperCertificate"
```

Se espera `Status: Valid` y un `TimeStamperCertificate` distinto de nulo. Un
`HashMismatch` significa que se tocó el fichero después de firmarlo; un
`NotSigned`, que el `SignTool` de Inno no se aplicó.

### 6.7 Qué no cambia

- El flujo de GPU, el pack CUDA, el runtime fijo y los cinco artefactos siguen
  igual.
- No hay `.pfx` en el repo ni contraseñas en el `.iss`: con token no hay
  fichero, y con Azure la autenticación es de la máquina.
- El modo `/DMyOffline` sigue compilándose a mano y también se firmaría con el
  mismo `SignTool`.
- La app no verifica su propia firma; no hay código que tocar.

---

## 7. Lo que este ticket no hace

- No compra ningún certificado ni crea ninguna cuenta de Azure.
- No modifica `packaging/silb.iss`.
- No cambia `build-installers.sh` ni el código.
- No firma binarios: los pasos del apartado 6 son el plan para el ticket que
  active la firma.

---

## 8. Fuentes (consultadas el 14/12/2026)

1. Microsoft, *SmartScreen reputation for Windows app developers* -
   <https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation>
   (actualizada el 17/08/2026). De aquí salen la tabla de tipos de firma, el
   fin del trato especial de EV y el precio inicial de Artifact Signing.
2. Microsoft, *What is Artifact Signing?* -
   <https://learn.microsoft.com/en-us/azure/artifact-signing/overview>
   (actualizada el 03/08/2026). Cambio de nombre y HSM FIPS 140-3 nivel 3.
3. Microsoft, *Quickstart: Set up Artifact Signing* -
   <https://learn.microsoft.com/en-us/azure/artifact-signing/quickstart>
   (actualizada el 20/11/2026). Países, particulares solo EE. UU./Canadá,
   suscripción de pago y plazos de validación.
4. Microsoft, *Artifact Signing FAQ* -
   <https://learn.microsoft.com/en-us/azure/artifact-signing/faq>
   (actualizada el 20/11/2026). Sin suscripción gratuita, sin EV, certificado
   de 3 días y comportamiento de SmartScreen.
5. Microsoft, *Set up signing integrations* -
   <https://learn.microsoft.com/en-us/azure/artifact-signing/how-to-signing-integrations>
   (actualizada el 03/08/2026). `signtool` + dlib +.NET 8, `metadata.json` y
   sello de tiempo de Microsoft.
6. Azure, *Artifact Signing pricing* -
   <https://azure.microsoft.com/en-us/pricing/details/artifact-signing/>.
   Basic 9,99 $/mes y Premium 99,99 $/mes.
7. Azure Retail Prices API, servicio "Trusted Signing" -
   <https://prices.azure.com/api/retail/prices?$filter=serviceName%20eq%20%27Trusted%20Signing%27>.
   Basic 9,99 $/mes, Premium 99,99 $/mes y 0,005 $/firma extra, vigentes desde
   el 01/06/2024.
8. SSL.com, *OV Code Signing* -
   <https://www.ssl.com/products/software-integrity/code-signing/ov/>.
   129 $/año (96,75 $/año a cinco años), YubiKey 379 $ y requisitos.
9. SSL.com, *EV Code Signing* -
   <https://www.ssl.com/products/software-integrity/code-signing/ev/>.
   349 $/año (149 $/año a cinco años), aviso sobre el token de EV y fin del
   trato especial de SmartScreen.
10. SSL.com, *IV Code Signing* -
    <https://www.ssl.com/products/software-integrity/code-signing/iv/>.
    129 $/año; no exige empresa, solo documento de identidad.
11. SSL.com, *Sole Proprietor EV Code Signing* -
    <https://www.ssl.com/products/software-integrity/code-signing/ev-sole-proprietor/>.
    359 $/año; EV para persona física sin sociedad, sin ventaja de SmartScreen.
12. SSL.com, *eSigner for Code* -
    <https://www.ssl.com/products/software-integrity/signing-service/>.
    Tier 1: 15 $/mes y 240 firmas; YubiKey a 249 $ en esta ficha (la de OV/EV
    lo marca a 379 $: confirmar en el carrito).
13. DigiCert, *Code Signing Certificates* -
    <https://www.digicert.com/signing/code-signing-certificates>.
    44 $/mes (696 $/año) y 62 $/mes (972 $/año), renovación automática.
14. Sectigo, *Code Signing certificates* -
    <https://sectigo.com/ssl-certificates-tls/code-signing>. Límite de 459 días desde el
    23/02/2026, reemisión anual y desde 536,25 $/año a cinco años.
15. Inno Setup, *[Setup]: SignTool* -
    <https://jrsoftware.org/ishelp/topic_setup_signtool.htm>; *[Files] section*
    (flags `sign` y `signonce`) -
    <https://jrsoftware.org/ishelp/topic_filessection.htm>; *SignedUninstaller*
    - <https://jrsoftware.org/ishelp/topic_setup_signeduninstaller.htm>;
    *Compiler Command-Line Parameters* (`-Sname=command`) -
    <https://jrsoftware.org/ishelp/topic_compilercmdline.htm>.

---

## Comprobación del ticket

- [x] Tres opciones: OV, EV con token y Azure Artifact Signing.
- [x] Cada una con precio de 2026 y fuente (apartado 2 y apartado 8).
- [x] Recomendación en una línea, con sí/no y motivo (apartado 4).
- [x] Riesgos de la opción elegida (apartado 5).
- [x] Qué cambia en el pipeline de Inno: `signtool`, orden del exe interno y
      del setup, hashes y verificación (apartado 6).
- [x] Sin comprar nada, sin tocar `silb.iss` ni el código.
