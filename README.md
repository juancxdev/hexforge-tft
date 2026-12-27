# HEXFORGE · TFT Comp Studio

Constructor de composiciones de **Teamfight Tactics** escrito en **Rust + egui**, sin WebView,
sin Chromium y sin backend. Guarda todo en un JSON local y trae un **overlay sin marco** para
consultar el tablero durante la partida.

Set 19 · **Prismatic Tour** (parche 19.1): 99 campeones, 102 objetos y 49 sinergias con sus
iconos reales, incluidos en el repositorio.

![Hexforge: vista principal](rust-app/native/preview.png)

---

## Qué hace

- **Biblioteca de composiciones** en el sidebar: crear, duplicar, eliminar, importar y exportar.
  Se permite dejar la lista vacía.
- **Nombre editable en línea** en el top bar: clic en el nombre (o en el lápiz) para editar con
  el texto seleccionado. `Enter` o el check aceptan, `Esc` o la X descartan y un clic fuera
  también acepta. El nombre vacío conserva el anterior.
- **Estado por composición**: la barra superior indica `BORRADOR` (dorado) o `GUARDADO` (verde).
  Los cambios viven en memoria hasta pulsar **Guardar**; al cambiar de composición no se pierde
  nada de lo guardado y los cambios sin guardar de otra composición no se mezclan.
- **Código de equipo (Team Planner)**: el botón `</>` importa códigos como
  `0240e4283ff4113ee41243e3f13fb000TFTSet19` (como composición nueva o añadiéndolos al nivel
  actual) y copia el código del tablero activo.
- **Campeones con desbloqueo**: los que necesitan una condición llevan un candado en el banco;
  el tooltip y el modal del campeón muestran cómo desbloquearlos.
- **Construcción por niveles** (Nv 4…10): cada nivel tiene su propio tablero 7×4 hexagonal
  (hexágonos reales, filas 2 y 4 escalonadas). Las pestañas `Nv 4 | Nv 7 | … | +` están sobre el
  tablero; `+` abre el selector de niveles. Un nivel nuevo empieza como **copia del nivel
  anterior** (tablero, variantes y condición OP) para solo editar las diferencias, y los niveles
  anteriores se conservan intactos. `Quitar nivel` (en la tarjeta lateral) elimina el nivel activo.
- **Banco (solo campeones)**: buscador con lupa, borde dorado al enfocar, botón `x` para
  limpiar y atajo `/` para enfocarlo; filtro `TIPO` y agrupación por coste. Los objetos ya no
  tienen pestaña aquí: se añaden desde el modal del campeón.
- **Panel izquierdo del tablero**:
  - Mini tarjeta del nivel activo con **FASE** (ronda en la que se sube: chips `2-1`, `2-5`,
    `3-2`, `3-5`, `4-2`, `5-1`, `6-1`), **REROLLS** (campo numérico), **GUÍA** (línea corta
    del leveling guide: oro e instrucción, p. ej. `30+ oro · Slow roll…`) y `Quitar nivel`.
  - **COMPO**: tarjetas de `Compo main` y de cada **variante** (`Variante 1`, …) con los
    campeones que usa cada una (el reemplazo de una variante se resalta en dorado) y el número
    de cambios. Solo se pueden crear variantes (máx. 3) cuando la compo main tiene campeones;
    se eliminan con clic derecho. Al elegir una variante, el campeón reemplazado se ve atenuado
    y en la esquina superior derecha de su hexágono aparece el reemplazo; se define
    seleccionando una unidad del tablero y luego un campeón del banco, y se quita con clic en el
    hexágono dorado o clic derecho sobre la unidad. Si se quita un campeón de la compo main,
    los reemplazos de variante que lo usaban se limpian solos.
- **Modal de campeón**: al hacer clic en una unidad del tablero (en la compo main) se abre su
  configuración: estrellas, **3 ranuras de objetos en horizontal**, nota del campeón,
  `Quitar del tablero`, añadir objeto en **cuadrícula** (buscador + categorías Completos,
  Componentes, Artefactos, Emblemas) y **recomendados** como iconos.
  - Los objetos normales se pueden repetir (hasta 3 veces, p. ej. 3× Guinsoo); los
    **artefactos** y los **radiantes** no se pueden repetir.
  - `Quitar del tablero` usa un estilo **outline rojo** y el botón de cerrar del modal es un
    icono oscuro con **X roja** y borde rojo al pasar el ratón, como el de eliminar composición.
  - **Clic en un objeto** equipado lo convierte en **Radiante** (`Radiante · Nombre`, se guarda
    como `radiant:<slug>` y se ve con marco dorado); clic de nuevo lo devuelve a normal. La **x**
    pequeña encima de cada ranura lo quita.
- **Condición OP** (en el panel derecho, debajo de Sinergias): elige un **campeón de la
  compo final** (nivel más alto) y el **objeto clave** (emblema, artefacto, completado…) que
  hace OP a la composición. Se abre un modal con los campeones de la compo final, buscador y
  categorías de objetos; la pareja se guarda por nivel (`op_condition`) y se muestra con sus
  iconos. Al añadir un nivel nuevo se copia la del nivel anterior y se puede cambiar o quitar.
- **Unidades**: retrato recortado, estrellas, coste e items en la parte inferior. Arrastrar para
  mover o intercambiar, `Supr` o clic derecho para quitar.
- **Sinergias** calculadas en vivo con icono, tier y descripción en el panel derecho; debajo
  queda la tarjeta de **Condición OP**. (Las notas de nivel y generales se quitaron del panel;
  la nota de cada campeón sigue en su modal.)
- **Overlay**: ventana sin marco, transparente y siempre encima; se ajusta en alto al contenido
  (sin hueco bajo el tablero). Se arrastra desde el tirador. La **cabecera** (botones de nivel y
  cerrar) tiene fondo opaco para leerse bien; cada botón de nivel muestra `Nv X` y debajo su
  **fase** de subida (`2-1`, `3-2`, …), de modo que todas las fases se ven de un vistazo sin
  cambiar de pestaña, y al pasar el ratón muestra la guía completa (`Fase` + instrucción +
  `Rerolls`). El campo hexagonal completo queda debajo, con estrellas en cada unidad (mismo badge
  que el tablero) e items. Al pasar el
  ratón por un campeón: emblemas (rasgos), texto de **desbloqueo** si lo tiene y, en una sola
  fila, dos columnas: `Necesarios` (items equipados) y `Recomendados`. Cada objeto muestra a su
  derecha la **receta con imágenes** de sus componentes (`[icono] + [icono]`; `Artefacto`/`Emblema`
  si no tiene receta). El botón de cerrar es opaco y visible.
- **Fondo del body**: color `#171c24` con la ilustración de contenido al 80 %, sin deformar
  (por debajo de 1280 px de ancho se recorta por la derecha).

## Requisitos

- Windows 10/11 de 64 bits.
- [Rust](https://rustup.rs) (toolchain MSVC) y **Visual Studio Build Tools** con el componente
  *Desktop development with C++*.
- Opcional: Windows SDK (solo para la firma local descrita abajo).

## Cómo ejecutarla

**Doble clic** en la raíz del proyecto:

```
iniciar-nativo.bat
```

Compila en **release**, prepara la firma local y abre la app.

También desde una terminal, en la raíz del proyecto:

```powershell
# release (lo que usa el .bat)
cargo build --release

# desarrollo, con consola de depuración
cargo run
```

El proyecto es un *workspace* de Cargo: la raíz tiene el `Cargo.toml` del workspace y el crate
de la app está en `rust-app/native`. El ejecutable queda en:

```
target\release\hexforge-native.exe
```

La primera compilación tarda unos minutos; después se reutiliza la caché. No hace falta fijar
el directorio de trabajo: la app busca `assets/` subiendo desde el ejecutable y desde el
directorio actual (o usa `HEXFORGE_ASSETS` si defines la ruta).

### Firma local (Smart App Control)

`rust-app/native-run.ps1` llama a `rust-app/setup-signing.ps1`, que crea un certificado
autofirmado `CN=Hexforge Local Build`, lo marca como de confianza para el usuario y compila el
wrapper `rustc-wrapper/HexforgeRustcWrapper.cs`. Ese wrapper firma el ejecutable en cada build,
porque Smart App Control bloquea binarios sin firmar. Si el certificado o el wrapper no existen,
se regeneran solos.

## Dónde se guarda

- Composiciones y ajustes: `%LOCALAPPDATA%\Hexforge\native-state.json`.
- **Guardar** es explícito: escribe el snapshot en disco. Al cerrar la app solo se vuelca lo
  último guardado; los cambios en borrador se descartan.
- **Exportar/Importar** trabajan con `%USERPROFILE%\Downloads\hexforge-composiciones.json`
  (o `%LOCALAPPDATA%\Hexforge\` si no existe Descargas) y fusionan por `id`.

## Atajos

- `1`…`8`: seleccionan el 1.er, 2.º, … nivel de la composición.
- `Supr`: quitar la unidad seleccionada.
- `Esc`: cerrar selección, edición de nombre o ajustes del overlay.
- Arrastrar y soltar para mover campeones y equipar objetos.

## Estructura

```
hexforge/
├── iniciar-nativo.bat          # compila en release y abre la app
├── Cargo.toml                  # workspace de Cargo (perfil release)
├── Cargo.lock
├── rust-app/
│   ├── native/                 # app Rust + egui (todo el código de la app)
│   │   ├── src/
│   │   │   ├── main.rs         # ventana principal, fuentes, estilos y viewports
│   │   │   ├── builder.rs      # sidebar, top bar, tablero, banco, sinergias y detalle
│   │   │   ├── overlay.rs      # overlay transparente, hover y tooltip
│   │   │   ├── app.rs          # estado compartido, dirty/guardado y acciones
│   │   │   ├── model.rs        # composiciones, niveles y persistencia
│   │   │   ├── data.rs         # datos del Set 19 (incluidos en el binario)
│   │   │   ├── synergy.rs      # cálculo de sinergias y tiers
│   │   │   ├── assets.rs       # texturas PNG y SVG (resvg)
│   │   │   ├── hex.rs          # geometría hex y recorte de retratos
│   │   │   └── theme.rs        # paleta y helpers de dibujo
│   │   ├── preview.png
│   │   └── Cargo.toml
│   ├── native-run.ps1          # firma local + cargo run --release
│   ├── setup-signing.ps1       # certificado local y wrapper de rustc
│   └── rustc-wrapper/          # fuente del wrapper que firma el .exe
├── data/
│   └── tft-set19.json          # datos del juego (se incrustan al compilar)
├── assets/
│   ├── champions/              # 99 retratos
│   ├── items/                  # 102 iconos
│   ├── traits/                 # 49 SVG de sinergia + badges de tier
│   └── ui/                     # marca, arte del sidebar y fondo del body
└── README.md
```

`data/tft-set19.json` se compila dentro del binario con `include_str!`; si lo cambias hay que
recompilar. Los iconos se leen de `assets/` en tiempo de ejecución, así que al mover el `.exe`
fuera del repositorio hay que copiar `assets/` junto a él.

## Limitaciones conocidas

- No detecta partidas ni lee el cliente de Riot: el cambio de nivel y la fase de subida son manuales.
- Las recomendaciones de objetos son estáticas por campeón (no hay estadísticas en vivo).
- El overlay no se dibuja sobre juegos en **fullscreen exclusivo**; usa TFT en ventana sin bordes.
- No es una herramienta oficial ni está afiliada a Riot Games ni a Mobalytics.
