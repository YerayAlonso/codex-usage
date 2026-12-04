<p align="center">
  <img src="../src/logo.svg" width="104" height="104" alt="">
</p>
<h1 align="center">Codex Usage</h1>
<p align="center"><strong>Monitor lleuger de quota de Codex per a la safata del sistema.</strong></p>
<p align="center">
  <a href="https://github.com/YerayAlonso/codex-usage/releases">↓ Versions</a> ·
  <a href="../README.md">🌐 English</a> ·
  <a href="../LICENSE">Llicència MIT</a>
</p>

<p align="center">
  <img src="images/usage-ca.png" width="460" alt="Panell de consum amb les barres de quota de cinc hores i setmanal, el temps fins al reinici i dos crèdits de restabliment">
  <br>
  <em>Panell de consum amb dades de mostra</em>
</p>

## Ús

- 📊 **Arcs superiors, més curts:** límit de 5 hores. **Inferiors, més llargs:** setmanal.
  Les dues meitats queden separades per un espai visible.
- Cada meitat té un **arc gruixut de quota** i un **arc fi de temps fins al reset**.
- El selector **Restant / Utilitzat** de la capçalera canvia coherentment els arcs
  de quota, les barres, els percentatges i els títols del panell i de la tooltip.
  Es desa immediatament i el mode inicial és Utilitzat.
- El temps sempre representa quant falta per al reset, independentment del mode.
- Un **punt vermell central** indica que algun límit conegut té la quota restant
  esgotada. Un 0% utilitzat no activa aquest avís. Un punt ambre indica dades
  antigues o desconegudes, sense inventar un zero ni un restabliment.
- 🖱️ **Safata del sistema.** Un clic a la icona obre el panell i un clic dret obre el menú natiu.
- Tres pestanyes: **Consum, Configuració i Activitat**.
- Finestra compacta de 460 × 600 punts, ajustada a l’àrea útil del monitor i al DPI.
  Només hi ha la creu nativa del sistema. Escape també tanca el panell.
- Sense scroll: historial paginat i detalls llargs dividits en pàgines completes.
- ⏱️ **Actualització automàtica.** Consultes de quota cada 5 minuts, també amb el panell tancat.
- 🌐 **Sis idiomes.** Català, castellà, anglès, francès, alemany i italià. Detecció
  de l’idioma del sistema amb anglès com a alternativa. L’idioma es pot seleccionar i desar a Configuració;
  també s’aplica al menú de safata, les dates, els errors i els esdeveniments nous.

La sessió és la de **Codex CLI**, que ha d’estar instal·lat i connectat a ChatGPT.
L’app no llegeix ni copia credencials. Les respostes externes de Codex i del sistema,
i els esdeveniments històrics importats, poden conservar el seu idioma original.

### Configuració

- Idioma.
- Restant / Utilitzat, des de la capçalera i independent de la resta de canvis pendents.
- Enviar un prompt mínim després del pròxim reset de quota.
- Iniciar amb la sessió (només en versions compilades).
- **Cerca actualitzacions**, disponible a les versions publicades amb actualitzador.
  L’app també cerca i instal·la versions noves en segon pla amb el panell tancat.
- **Opcions avançades:** model i ruta absoluta opcional de l’executable de Codex.
  El camp buit activa la detecció automàtica. A Windows cal `codex.exe`, no `.cmd` o `.bat`.

El model inicial és `gpt-6-luna`, heretat de la configuració original; canvia’l si
Codex no l’admet. El cicle i l’inici amb sessió estan desactivats per defecte.
El cicle funciona directament a l’app i no necessita cap tasca del Programador de Windows.

**Enviar `Responde solo: OK` pot consumir quota, però no restableix límits ni gasta
crèdits de restabliment.** El restabliment és una operació independent i sempre
requereix confirmació. No es gasten crèdits automàticament.

## Consum i fiabilitat

L’app està feta amb **Tauri 2 i Rust**. Sense Electron, Chromium inclòs, Node
resident ni framework de frontend. El procés resident només manté el nucli Rust,
dos treballadors asíncrons, temporitzadors i l’estat. El webview es crea en obrir el panell i es **destrueix**
en tancar-lo. No hi ha animacions ni bucles de consulta contínua.
Codex només s’executa durant les operacions i després es tanca.
La icona es redibuixa una vegada per minut per actualitzar els arcs de temps,
sense animacions ni consultes addicionals a Codex. Les quotes es llegeixen cada 5 minuts.
«Surt», al menú de safata, tanca tota l’app.

Si encara no s’ha registrat cap intent, el cicle envia el primer prompt quan
s’activa. Després de cada intent, l’app consulta la quota i desa l’hora del
primer reset futur que indica Codex. El prompt següent s’envia un cop passada
aquesta hora. Si encara no es coneix l’hora del reset, el cicle espera una altra
consulta de quota. Després d’una suspensió o d’un reinici, es fa com a màxim un
intent pendent.

- Temps màxim de protocol: 25 s; prompt: 120 s.
- Operacions serialitzades i una sola instància de l’app.
- Si falla una lectura, es conserven les dades anteriors marcades com a antigues.
- El prompt s’executa en un directori propi, en mode només lectura, sense
  configuració d’usuari, eines de shell, MCP, plugins o hooks.
- Disponibilitat de crèdits i compte verificats de nou abans de consumir-ne un.
- Clau d’idempotència desada **abans** de restablir la quota; es conserva en errors
  incerts, també després de reiniciar l’app. No eliminis `state.json` per reintentar.
- Només els últims 80 esdeveniments en memòria. Logs d’aproximadament 1 MiB amb dos
  fitxers anteriors. Els fitxers són llegibles en anglès i inclouen claus de
  traducció perquè el panell pugui mostrar-los en l’idioma seleccionat.

Revisa els logs abans de compartir-los. Els diagnòstics són limitats i s’oculten
formats de credencials comuns, però no es pot garantir que qualsevol sortida externa
no contingui informació personal.

## Dades locals i migració

«Obre la carpeta de logs» porta al directori exacte:

| Sistema | Directori |
|---|---|
| Windows | `%APPDATA%\dev.codex.usage` |
| macOS | `~/Library/Application Support/dev.codex.usage` |
| Linux | `$XDG_DATA_HOME/dev.codex.usage`, habitualment `~/.local/share/dev.codex.usage` |

- `state.json`: configuració, idioma, programació i possible clau de restabliment pendent.
- `codex-usage.log`, `codex-usage.1.log`, `codex-usage.2.log`: esdeveniments JSONL.
- `workspace/`: directori de treball propi.

En el primer inici es migra automàticament l’antic directori `dev.ciclo.codex`
si el nou encara no existeix, mitjançant un canvi de nom atòmic. Es conserven
configuració, programació, claus pendents i logs; els noms dels logs també s’actualitzen.
Si els dos directoris ja existeixen, no es fusionen ni se sobreescriuen estats.
Un `state.json` invàlid no se sobreescriu silenciosament.
Tanca qualsevol versió anterior abans d’obrir la nova, per evitar dos nuclis actius.

## Desenvolupament i proves

Node.js 22.12+, npm, Rust estable 1.90+ i els
[requisits natius de Tauri](https://v2.tauri.app/start/prerequisites/).
A Windows: eines C++ de Visual Studio i WebView2. A Linux: GTK 3, WebKitGTK 4.1
i suport AppIndicator.

```sh
npm ci
npm run dev
# Obrir el panell inicialment:
npm run dev -- -- --show

npm run check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
```

`npm run verify` agrupa les comprovacions de metadades, frontend, format Rust,
Clippy i proves natives. La llicència del projecte és [MIT](../LICENSE).

Les proves habituals són offline i no gasten quota ni crèdits. Els sis diccionaris
de `locales/` són compartits entre Rust i TypeScript; les proves comproven les claus
i els paràmetres de totes les traduccions.

Prova d’integració opcional, **només de lectura**:

```sh
cargo test --manifest-path src-tauri/Cargo.toml live_read_only_usage -- --ignored --nocapture
```

En desenvolupament, el frontend es recompila automàticament. Tanca i reobre el
panell per carregar els canvis.

Per comprovar la distribució de les targetes als sis idiomes i en mides compactes,
obre la vista de desenvolupament (`http://127.0.0.1:1420`) i executa a la consola:

```js
await (await import("/layout.browser.mjs")).checkLayout()
```

Aquesta comprovació fa servir dades simulades i verifica que els textos queden
dins del marge interior de cada targeta, sense solapaments ni scroll. El mòdul
de prova només es publica al servidor de desenvolupament, no a l’app compilada.

## Compilar

Executa al sistema de destí:

```sh
# Windows
npm run build -- --bundles nsis
# macOS
npm run build -- --bundles app,dmg
# Linux
npm run build -- --bundles deb,appimage
```

Executable Windows: `src-tauri/target/release/codex-usage.exe`.
Instal·ladors: `src-tauri/target/release/bundle/`.
L’usuari final no necessita Node ni Rust. Els paquets no estan signats.

Windows és la primera plataforma validada. macOS i Linux requereixen compilació
i comprovació als sistemes corresponents. A Linux, «Obre Codex Usage» al menú natiu
substitueix els esdeveniments de clic que alguns escriptoris no suporten.
