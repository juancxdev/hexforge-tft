# HEXFORGE · TFT Comp Studio

Constructor de composiciones de Teamfight Tactics con biblioteca local, tres etapas por composición
y un overlay pensado para consultar el tablero durante la partida.

- Set 19 · **Prismatic Tour** (parche 19.1).
- 99 campeones, 102 objetos y 49 sinergias.
- Sinergias con icono real y badge de tier: bronce, plata, oro, prismático o único.
- Datos e iconos incluidos localmente: no depende de Mobalytics para cargar.
- Sin backend y sin cuentas. La app nativa guarda en un JSON local; la web/Tauri/Electron usan
  `localStorage`.

---

## Cómo abrirla

### App nativa Rust / egui (recomendada)

Haz doble clic en **`iniciar-desktop.bat`** (o `iniciar-nativo.bat`).

- UI escrita en **Rust puro con egui**: sin Chromium, sin WebView2 y sin motor web.
- Un solo proceso (`hexforge-native.exe`). No aparecen procesos `msedgewebview2.exe`.
- Incluye biblioteca de composiciones, tres etapas, tablero 7×4, arrastrar y soltar,
  estrellas, items, sinergias con iconos y badges, notas y autoguardado.
- El tablero replica la geometría del HTML: **hexágonos reales**, filas 2 y 4 escalonadas,
  retrato recortado en hexágono, coste circular arriba a la izquierda, estrellas arriba y
  **grupo de items centrado** en la parte inferior.
- El botón `Overlay` abre una **ventana sin marco, transparente y siempre encima**, sin barra
  de navegador ni título. Se arrastra desde el tirador de puntos de la esquina superior izquierda.
- El overlay muestra el **campo hexagonal completo** (incluidos los huecos) para leer las
  posiciones exactas. Hover real: el campeón pasa a 100 % de opacidad y se amplía, con la ficha
  de nombre, coste, estrellas, traits, **Necesarios** y **Recomendados**.
- Ajustes del overlay: opacidad del fondo (25–100 %) y escala (75–150 %).
- Consumo medido en esta máquina: **~59 MB de RAM privada** con la ventana principal y
  **~63 MB con el overlay abierto** (frente a ~156 MB de Tauri y ~500 MB de Discord).
- Guarda en `%LOCALAPPDATA%\Hexforge\native-state.json`. En el primer arranque intenta
  importar automáticamente las composiciones de la app Tauri/WebView2.

La primera compilación tarda unos minutos; después se reutiliza la caché. `iniciar-desktop.bat`
compila en **release** por defecto. Smart App Control sigue activo: `rust-app/native-run.ps1`
prepara el certificado local y el wrapper de `rustc` firma el ejecutable antes de abrirlo.

### App Rust / Tauri (alternativa con WebView2)

`iniciar-rust.bat` abre la versión **Rust + Tauri 2 + WebView2**. Usa el mismo frontend HTML/CSS,
también tiene overlay sin marco y comparte el flujo de trabajo. Consume más RAM porque incluye
el motor de Edge. Su primer arranque compila con `rust-app/run.ps1`.

### Electron y navegador

La versión Electron anterior queda como respaldo en `iniciar-electron.bat` (carpeta `desktop/`).
También puedes usar **`iniciar.bat`** y abrir `http://localhost:5519/` en el navegador: usa
Document Picture-in-Picture o una ventana normal, pero el navegador conserva su propio marco,
así que para el overlay limpio usa la app nativa.

### Versión web / navegador

También puedes usar **`iniciar.bat`** y abrir `http://localhost:5519/` en el navegador.
Esta versión usa Document Picture-in-Picture o una ventana normal; el navegador no permite
quitar el marco de la ventana, así que para el overlay limpio usa la app de escritorio.

Se abre `http://localhost:5519/` en tu navegador y se inicia un servidor PowerShell mínimo.
Para detenerlo, cierra la ventana de la consola o pulsa `Ctrl+C`.

> El servidor local es importante para que el overlay flotante (Document Picture-in-Picture),
> las ventanas emergentes y el almacenamiento compartido funcionen de forma consistente.

También puedes abrir `index.html` directamente, pero algunos navegadores limitan el modo
siempre visible o las ventanas emergentes cuando la página usa `file://`.

### Navegador recomendado

Chrome, Brave o Edge actualizados. El modo **siempre visible** utiliza la API
`documentPictureInPicture` (Chromium 116+). Si tu navegador no la permite, Hexforge intenta
abrir el overlay en una ventana normal y, si el bloqueador de ventanas emergentes también
lo impide, muestra un diálogo con `Abrir overlay en ventana` y `Vista previa aquí`.

---

## Flujo de uso

1. **Biblioteca**: crea una composición con `Nueva composición`. También puedes duplicar,
   eliminar, importar y exportar composiciones en JSON.
2. **Tres etapas**: cada composición guarda un tablero independiente para
   **Temprano**, **Medio** y **Tardío**. Puedes copiar una etapa sobre otra o limpiarla.
3. **Tablero**: haz clic en un campeón del banco y luego en una casilla, o arrástralo.
   - Doble clic en un campeón del banco lo coloca en el primer hueco libre.
   - Arrastra una unidad de una casilla a otra para moverla o intercambiarla.
   - Botón `×` sobre la unidad, `Supr` o el inspector para quitarla.
4. **Cambiar entre campeones y objetos**: usa el interruptor
   `Objetos [switch] Campeones` de la cabecera del banco. Es un
   `<input type="checkbox">` real; marcado = campeones, desmarcado = objetos.
5. **Items**: en modo objetos elige uno y haz clic sobre un campeón, o arrástralo desde
   el banco hasta el tablero. Al arrastrar verás el aviso “Suelta el objeto sobre un campeón”
   y los campeones válidos se iluminan. Si seleccionas antes un campeón, el detalle del objeto
   muestra el botón **Equipar a [campeón]**. Cada campeón tiene 3 ranuras visibles con el
   nombre completo del objeto. Si no le asignas items, el overlay usará automáticamente
   los **items recomendados genéricos** del campeón (los del Set 19 de Mobalytics).
6. **Guardado**: todo se guarda solo en `localStorage` con cada cambio. El indicador
   `Guardado` de la cabecera confirma la escritura. `Ctrl+S` fuerza un guardado.
7. **Overlay**: pulsa `Overlay` en el editor o en una tarjeta de la biblioteca.
   - **No espera a que empiece la partida**: se abre inmediatamente al pulsar el botón.
   - `Overlay` intenta abrir una ventana **siempre visible** (Document Picture-in-Picture).
   - Si el navegador no la permite, Hexforge abre una ventana normal. Si el bloqueador
     de ventanas emergentes impide ambas, aparece un diálogo con `Abrir overlay en ventana`
     y `Vista previa aquí`, para que nunca te quedes sin verlo.
   - `Ventana` abre directamente el overlay en una ventana normal, arriba a la izquierda.
   - El overlay queda reducido a lo esencial: selector **Temprano / Medio / Tardío** y tablero.
     No muestra branding, nombre de composición, contadores ni notas.
   - Los campeones están atenuados por defecto (fondo al 58%). Al pasar el cursor, ese campeón
     recupera el 100% de opacidad y aparece su ficha: nombre, coste, estrellas, traits,
     **items necesarios** (los que definiste) y **items recomendados** genéricos.
   - Haz clic en un campeón para fijar la ficha.
   - Ajustes: opacidad del fondo, tamaño y composición activa.
   - Teclas `1`, `2`, `3` cambian de etapa; `Esc` cierra ajustes/tooltip.

> Document Picture-in-Picture puede no estar disponible en todos los navegadores.
> En Brave, si `Siempre visible` no funciona, usa `Ventana` o el modo OBS; el overlay
> seguirá funcionando igual, solo que no quedará fijado encima del juego.

### Modo OBS / streaming

Añade una **Fuente de navegador** en OBS con esta URL (sustituye el ID de la composición):

```
http://localhost:5519/index.html#/overlay/ID_DE_LA_COMPOSICION?obs=1
```

- El modo `obs=1` oculta la barra de herramientas y deja el fondo transparente.
- Tamaño sugerido: 500 × 450. Puedes recortar o escalar la fuente.
- Para elegir el ID: abre la composición en Hexforge y copia el ID de la URL, o usa el botón
  `Overlay`/`Ventana` y copia la URL de la ventana resultante.

### Durante la partida

- TFT en **ventana sin bordes** o ventana normal funciona mejor que pantalla completa exclusiva.
  Un overlay web no puede dibujarse por encima de un juego en fullscreen exclusivo.
- El modo PiP permanece por encima de otras ventanas; puedes arrastrarlo y redimensionarlo.
- El modo OBS es ideal si ya transmites o si usas una captura de pantalla.

---

## Persistencia y copias de seguridad

- **App nativa**: `%LOCALAPPDATA%\Hexforge\native-state.json`, un JSON legible con todas las
  composiciones y ajustes. Cada cambio se guarda automáticamente (~0.5 s después de editar).
- **Tauri / Electron / navegador**: `localStorage`, clave **`hexforge:v1`**.
- **Exportar** escribe `%USERPROFILE%\Downloads\hexforge-composiciones.json` (o
  `%LOCALAPPDATA%\Hexforge\` si no existe Descargas). **Importar** lee ese mismo archivo y
  fusiona las composiciones por `id`.
- El primer arranque de la app nativa intenta importar automáticamente las composiciones del
  `localStorage` de Tauri/WebView2. Si ya tiene estado propio, no lo sobrescribe.
- Borrar `native-state.json` (o la carpeta `%LOCALAPPDATA%\Hexforge`) borra las composiciones
  nativas; exporta antes si quieres conservarlas.

---

## Datos del juego

Los archivos generados están en:

- `data/tft-set19.json` — datos legibles (campeones, sinergias, objetos, recomendaciones).
- `data/tft-set19.js` — el mismo contenido en formato `window.TFT_DATA` para que la app
  funcione sin `fetch` y sin servidor.
- `assets/champions/` — 99 iconos de campeón.
- `assets/items/` — 102 iconos de objeto.
- `assets/traits/` — 49 iconos SVG de sinergia y `badges/` con los fondos bronce, plata, oro y único.

Fuente original: **mobalytics.gg/tft/comp-builder**, Set 19. Los textos de sinergias y objetos
se conservan en inglés porque provienen del juego. Las recomendaciones genéricas de items son
las que expone la fuente para cada campeón.

### Validar assets

```powershell
.\rust-app\validate-assets.ps1
```

Comprueba que cada campeón, objeto y trait de `data/tft-set19.json` tenga su archivo, que los
PNG sean **PNG reales** (no JPEG/WebP renombrados), que los traits sean SVG y que las
referencias de `recommended` y `buildsFrom` existan. Devuelve código de error si algo falla.

En la extracción inicial había 5 objetos con extensión `.png` pero contenido JPEG
(`dragons-claw`, `hextech-gunblade`, `ionic-spark`, `titans-resolve`, `tacticians-crown`).
Se convirtieron a PNG real y la app además acepta JPEG como respaldo.

Para actualizar el set, reemplaza `data/tft-set19.json` y regenera `data/tft-set19.js` con:

```js
// En la consola del navegador, con el JSON cargado:
window.TFT_DATA = { /* ... */ };
```

o simplemente mantén el mismo formato y edita el `.js` con `window.TFT_DATA = { ... };`.

---

## Estructura del proyecto

```
hexforge/
├── index.html
├── iniciar-desktop.bat  # app nativa Rust/egui, release
├── iniciar-nativo.bat
├── rust-app/
│   ├── native/          # app nativa Rust + egui (sin motor web)
│   │   ├── src/
│   │   │   ├── main.rs      # ventana principal, estilos y viewport del overlay
│   │   │   ├── builder.rs   # biblioteca, tablero, banco, sinergias e inspector
│   │   │   ├── overlay.rs   # overlay transparente, hover y tooltip
│   │   │   ├── app.rs       # estado compartido y acciones
│   │   │   ├── model.rs     # composiciones, persistencia e importación
│   │   │   ├── data.rs      # datos del Set 19
│   │   │   ├── synergy.rs   # cálculo de sinergias
│   │   │   ├── assets.rs    # texturas PNG y SVG (resvg)
│   │   │   └── theme.rs     # colores, etapas y dibujo
│   │   └── Cargo.toml
│   ├── native-run.ps1   # prepara firma y compila/abre la app nativa
│   ├── native-capture.ps1 # utilidad de desarrollo: captura y clic real
│   ├── run.ps1          # sincroniza frontend, prepara firma y compila/abre Tauri
│   ├── setup-signing.ps1
│   ├── sync-frontend.ps1
│   ├── rustc-wrapper/   # wrapper que firma build scripts para Smart App Control
│   └── src-tauri/       # Rust + Tauri (alternativa con WebView2)
├── iniciar-rust.bat     # alternativa Tauri
├── iniciar-electron.bat # respaldo Electron
├── desktop/             # implementación Electron legacy
├── iniciar.bat          # versión navegador
├── serve.ps1
├── css/
│   ├── app.css
│   └── overlay.css
├── js/
│   ├── core.js      # índices, reglas de sinergias, formato
│   ├── store.js     # localStorage, import/export, ejemplo
│   ├── overlay.js   # HUD, tooltip, PiP, ventana OBS y escritorio
│   └── app.js       # router, biblioteca y editor
├── data/
│   ├── tft-set19.json
│   └── tft-set19.js
├── assets/
│   ├── champions/   # iconos locales
│   ├── items/
│   ├── traits/      # iconos SVG y badges de tier
│   ├── favicon.svg
│   └── placeholder.svg
└── README.md
```

La app nativa lee los datos y los iconos directamente de `data/` y `assets/` cuando se ejecuta
desde el repositorio. Para distribuir el `.exe` fuera de él, copia `assets/` junto al ejecutable
(o define `HEXFORGE_ASSETS` con la ruta).

---

## Ver consumo de recursos

```powershell
.\ver-recursos.ps1
.\ver-recursos.ps1 -Watch
```

O haz doble clic en **`ver-recursos.bat`** para verlo actualizándose cada 2 segundos.
El script detecta automáticamente `hexforge-native.exe` (app nativa) o `hexforge.exe` (Tauri)
y recorre sus procesos hijos. Muestra:

- RAM residente privada (la cifra más cercana al consumo real).
- Commit privado.
- Suma de working sets (referencia, no es RAM única).
- CPU instantánea y porcentaje sobre la RAM del sistema.

**App nativa (Rust + egui), medido en esta máquina:**

- Ventana principal: **~59 MB** de RAM residente privada, ~121 MB de commit, **1 solo proceso**.
- Con el overlay abierto: **~63 MB** de RAM residente privada.
- CPU en reposo: **0 %** (no hay bucle de repintado forzado).
- No hay procesos `msedgewebview2.exe`.

**Comparación en la misma máquina:**

| App | RAM privada residente | Procesos |
|---|---|---|
| Hexforge nativo (egui) | ~59–63 MB | 1 |
| Hexforge Tauri (WebView2) | ~156 MB | 8 |
| Discord Electron | ~498 MB | 6 |

Tauri no es un solo proceso: usa WebView2 (el motor de Edge) y aparecen procesos
`msedgewebview2.exe` para navegador, GPU, renderer, utilidades y crashpad.

- **RAM residente privada**: páginas privadas que están ahora en RAM. Es la cifra más cercana
  al consumo real de la app.
- **Commit privado**: memoria privada reservada; puede incluir páginas no residentes.
- **Working set**: incluye DLLs compartidas; sumarlo entre procesos las cuenta varias veces.

Otras formas de verlo:

- **Administrador de tareas** → `Detalles` → añade columnas `Memoria (conjunto de trabajo activo)`,
  `Memoria privada`, `CPU` y `GPU`.
- **Monitor de recursos** (`resmon.exe`) → pestañas Memoria/CPU/Red.
- **Process Explorer** (Sysinternals) → árbol de procesos bajo `hexforge-native.exe`.

La app nativa ya se compila en **release** desde `iniciar-desktop.bat`. Para forzar una build
de depuración con consola: `iniciar-desktop.bat -Debug` (o `cargo run` dentro de `rust-app/native`).

---

## Límites conocidos

- No hay detección automática de la partida ni lectura del cliente de Riot.
  El cambio de etapa es manual (o con `1/2/3`).
- No se consultan estadísticas en vivo ni se generan recomendaciones nuevas:
  las recomendaciones genéricas son estáticas por campeón.
- El overlay no funciona sobre **fullscreen exclusivo**. Usa TFT en ventana sin bordes.
- La app de escritorio es la única forma de tener el overlay **sin marco ni título**.
  La versión navegador usa PiP o una ventana, y el navegador conserva su propio marco.
- En esta máquina, Smart App Control sigue activo. La app Rust funciona gracias a la firma
  local automática; si se borra el certificado o el wrapper, `setup-signing.ps1` lo regenera.
- La app nativa y las versiones Tauri/Electron/navegador tienen almacenamientos separados.
  Usa Exportar/Importar para mover composiciones entre ellas (la app nativa además intenta
  importar el `localStorage` de Tauri en su primer arranque).
- El overlay nativo no usa PiP ni OBS: es una ventana propia sin marco. El modo OBS y la
  vista previa integrada solo existen en la versión web.
- La app nativa replica la **geometría del tablero** (hexágonos, filas escalonadas, coste,
  estrellas y items centrados) y el overlay; el resto de la UI es una equivalencia funcional,
  no un clon pixel a pixel del HTML.
- La API de Picture-in-Picture puede requerir un gesto de usuario y estar limitada por el
  navegador. Si falla, Hexforge cae en el modo ventana.
- Herramienta no oficial. No está afiliada a Riot Games ni a Mobalytics.
