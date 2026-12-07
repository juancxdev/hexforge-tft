# HEXFORGE · TFT Comp Studio

Constructor de composiciones de Teamfight Tactics con biblioteca local, tres etapas por composición
y un overlay pensado para consultar el tablero durante la partida.

- Set 19 · **Prismatic Tour** (parche 19.1).
- 99 campeones, 102 objetos y 49 sinergias.
- Sinergias con icono real y badge de tier: bronce, plata, oro, prismático o único.
- Datos e iconos incluidos localmente: no depende de Mobalytics para cargar.
- Sin backend, sin cuentas y sin build: todo vive en `localStorage`.

---

## Cómo abrirla

### App de escritorio Rust / Tauri (recomendada para jugar)

Haz doble clic en **`iniciar-desktop.bat`** (o `iniciar-rust.bat`).

- La app nativa está hecha con **Rust + Tauri 2** y WebView2.
- El botón `Overlay` abre una **ventana sin marco, transparente y siempre encima**, sin barra
  de navegador, sin título y sin botones de pestaña. Se arrastra desde el tirador de puntos
  de la esquina superior izquierda.
- No necesita el servidor local: el frontend va empaquetado dentro del ejecutable.
- La primera compilación tarda unos minutos; después `cargo run` reutiliza la caché.
- Smart App Control bloquea ejecutables compilados localmente sin firma. `rust-app/run.ps1`
  crea un certificado local, lo pone en `TrustedPublisher` y usa un wrapper de `rustc` que
  firma los build scripts y el ejecutable final antes de ejecutarlos.
- Los datos de la app Tauri son su propio `localStorage`. Para pasar tus composiciones del
  navegador o de Electron: exporta el JSON y usa `Importar` en la app Tauri.

La versión Electron anterior queda como respaldo en `iniciar-electron.bat` (carpeta `desktop/`).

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

- Clave de `localStorage`: **`hexforge:v1`**.
- La biblioteca, los ajustes del overlay y la etapa activa por composición se guardan ahí.
- Usa **Exportar** (icono de descarga en la biblioteca) para descargar un JSON con todas
  las composiciones. **Importar** acepta ese mismo formato o un array de composiciones.
- Borrar los datos del navegador borra también las composiciones. Exporta antes si quieres
  conservarlas.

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
├── iniciar-desktop.bat  # app Rust/Tauri con overlay sin marco
├── iniciar-rust.bat
├── rust-app/
│   ├── run.ps1          # sincroniza frontend, prepara firma y compila/abre Tauri
│   ├── setup-signing.ps1
│   ├── sync-frontend.ps1
│   ├── rustc-wrapper/   # wrapper que firma build scripts para Smart App Control
│   └── src-tauri/       # Rust + Tauri (ventana principal y overlay)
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

---

## Ver consumo de recursos

Para la app Rust/Tauri:

```powershell
.\ver-recursos.ps1
.\ver-recursos.ps1 -Watch
```

O haz doble clic en **`ver-recursos.bat`** para verlo actualizándose cada 2 segundos.
El script busca `hexforge.exe` y todos sus procesos hijos de **WebView2** y muestra:

- Working set.
- RAM privada.
- CPU acumulada.
- Total y porcentaje sobre la RAM del sistema.

Importante: Tauri no es un solo proceso. Usa WebView2 (el motor de Edge) y aparecen procesos
`msedgewebview2.exe` para navegador, GPU, renderer, utilidades y crashpad.

- **RAM residente privada**: páginas privadas que están ahora en RAM. Es la cifra más cercana
  al consumo real de la app.
- **Commit privado**: memoria privada reservada; puede incluir páginas no residentes.
- **Working set**: incluye DLLs compartidas; sumarlo entre procesos las cuenta varias veces.

Ejemplo medido en esta máquina con la ventana principal abierta y el overlay cerrado:

- **RAM residente privada: ~128 MB** (0.39% de 32 GB).
- **Commit privado: ~341 MB**.
- **Suma de working sets: ~1.04 GB** (no es RAM única).
- 7 procesos; el proceso Tauri (`hexforge.exe`) usa solo ~4.7 MB residentes privados.
  La mayor parte es WebView2.

El overlay abierto añade otro renderer de WebView2 (aproximadamente 40–60 MB residentes más).

Otras formas de verlo:

- **Administrador de tareas** → `Detalles` → añade columnas `Memoria (conjunto de trabajo activo)`,
  `Memoria privada`, `CPU` y `GPU`; verás `hexforge.exe` y sus `msedgewebview2.exe`.
- **Monitor de recursos** (`resmon.exe`) → pestañas Memoria/CPU/Red.
- **Process Explorer** (Sysinternals) → árbol de procesos bajo `hexforge.exe`.
- **Administrador de tareas → Rendimiento → GPU** para ver el uso de GPU de WebView2.

La compilación actual de `iniciar-desktop.bat` es **debug**; para un consumo menor se puede
compilar en release con `cargo build --release` y ejecutar `target/release/hexforge.exe`.
El overlay abierto añade otro proceso renderer de WebView2, así que consume algo más.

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
- La app Tauri y la antigua Electron tienen almacenamientos separados. Usa Exportar/Importar
  para mover composiciones entre navegador, Electron y Tauri.
- La API de Picture-in-Picture puede requerir un gesto de usuario y estar limitada por el
  navegador. Si falla, Hexforge cae en el modo ventana.
- Herramienta no oficial. No está afiliada a Riot Games ni a Mobalytics.
