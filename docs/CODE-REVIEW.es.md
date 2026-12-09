# Gyro — Revisión de código Rust (v1.5.1)

Revisión del núcleo Rust (`crates/gyrotube-core`) y del shell Tauri (`apps/tauri/src-tauri`), hecha sobre el estado actual del repositorio y contrastada con la documentación de arquitectura (`docs/DESIGN.en.md`).

**Método.** Lectura completa de los módulos por subsistema, verificación manual de los hallazgos de mayor severidad (incluida una petición real a `youtube.com/iframe_api`) y ejecución real de compilación, linter y suite de pruebas.

**Estado medido.**

| Comprobación | Resultado |
| :--- | :--- |
| `cargo clippy -p gyrotube-core --features native-audio,js-solver --all-targets` | 0 avisos, 0 errores (compilación limpia desde cero) |
| `cargo clippy --workspace --all-targets` | 0 avisos |
| `cargo test -p gyrotube-core --features native-audio,js-solver` | 104 pasan, 0 fallan, 5 ignoradas |
| `cargo test -p gyrotube-core --lib` (lo que corre CI) | pasa, pero sin compilar `native_audio` ni `js_solver` |

Nota ambiental: con `TMP`/`TEMP` apuntando a `C:\Users\...\AppData\Local\Temp`, 14 pruebas fallan con `PermissionDenied` al crear directorios temporales; apuntando a `target/dev-tmp` pasan las 104. Es una restricción del entorno de esta sesión, no del proyecto.

---

## 1. Resumen ejecutivo

| # | Severidad | Subsistema | Problema |
| :--- | :--- | :--- | :--- |
| 1 | **P0** | SPIN / Jam | Servidor LAN en `0.0.0.0:8765` sin token, sin `Origin` y sin `Content-Type`: cualquiera en la red controla la reproducción, y una web cualquiera puede encolar por CSRF |
| 2 | **P0** | InnerTube | `extract_base_js_url` no reconoce el `iframe_api` real (barras escapadas `\/`): el solucionador QuickJS nunca obtiene `base.js`, así que `signatureCipher` y el parámetro `n` quedan sin resolver |
| 3 | **P0** | Streaming | `yt-dlp` se lanza con `stderr` en tubería y nadie lo drena, y la espera del primer bloque no tiene timeout: la resolución de audio puede colgarse indefinidamente |
| 4 | **P0** | Audio nativo | Un `seek` hacia zona aún no descargada espera 15 s y devuelve error fatal: la pista se mata en vez de esperar o rechazar el salto |
| 5 | P1 | Streaming | `Range: bytes=100-50` desborda `end - start + 1`: panic en dev, `Content-Length` absurdo en release |
| 6 | P1 | Streaming | Con tamaño desconocido se inventa un total de 32 MiB: `Content-Length` mentiroso y reproducción rota en el camino de respaldo |
| 7 | P1 | Streaming | La copia final a caché no es atómica y descarta el error: un fichero truncado se sirve para siempre |
| 8 | P1 | Importador | El emparejamiento con Spotify acepta la canción equivocada si coincide el artista (umbral 30, el artista solo ya suma 35) |
| 9 | P1 | Letras | `out.truncate(pos)` con un índice calculado sobre `to_lowercase()`: panic con títulos Unicode |
| 10 | P1 | Audio nativo | El `Mutex` global y las asignaciones se ejecutan dentro del callback de `cpal` con prioridad `TIME_CRITICAL` |

---

## 2. P0 — corregir antes del próximo release

### 2.1. El Jukebox Wi-Fi no tiene autenticación y acepta CSRF

`crates/gyrotube-core/src/jam.rs:124` escucha en `0.0.0.0:8765`; `jam.rs:173-174` construye la URL y el QR sin token (`http://<ip>:<puerto>`); el router (`jam.rs:254-498`) no valida token, ni cookie, ni `Origin`, ni `Host`. El cuerpo de `/api/queue/add` se deserializa directamente (`jam.rs:356`), de modo que un `POST` con `Content-Type: text/plain` desde cualquier página abierta en el equipo del anfitrión es una petición CORS "simple" y se ejecuta.

Consecuencias:
- Cualquiera en la misma red lee `/api/state` (posición, cola, nombres del host), reproduce audio desde `/api/audio` y encola pistas.
- Con `allow_controls` activo, cualquiera mueve la cola y controla la reproducción.
- Una web maliciosa puede encolar en `127.0.0.1:8765` sin que el usuario lo sepa.

Además `jam.rs:240-250` acumula IPs de clientes en `guests` sin caducidad ni RAII y las publica en `/api/state`, así que un escaneo de puertos infla el contador y expone las IPs de los invitados.

Corrección: token aleatorio por sesión validado en todas las rutas (comparación en tiempo constante), sesión vía cookie `HttpOnly; SameSite=Strict` tras `GET /?t=<token>`, comprobación de `Origin`/`Sec-Fetch-Site` en los `POST`, límite por IP y por ruta, y contador de invitados con guard de drop y TTL.

La documentación (`docs/DESIGN.en.md`, §5.1) afirma que existe "token authentication (`/?t=<token>`)": ya no es cierto.

### 2.2. El solucionador JS nunca encuentra `base.js`

`crates/gyrotube-core/src/innertube/js_solver.rs:176` busca `"/s/player/"` en el cuerpo de `https://www.youtube.com/iframe_api`. La respuesta real es:

```
var scriptUrl = 'https:\/\/www.youtube.com\/s\/player\/65ba00d2\/www-widgetapi.vflset\/www-widgetapi.js';
```

Las barras van escapadas, así que la búsqueda falla y `get_player_js` devuelve `Err("Could not extract base.js URL...")`. Comprobado con una petición real durante esta revisión.

Incluso si la cadena llegara sin escapar, `js_solver.rs:178` corta en el primer `\` y `js_solver.rs:180-181` devolvería la URL de `www-widgetapi.js` (el cargador del IFrame API, no el reproductor), con lo que la rama que construye `player_ias.vflset/.../base.js` (`js_solver.rs:183-191`) es inalcanzable.

Efecto en cascada:
- Todo formato servido como `signatureCipher` se descarta sin traza en `player.rs`.
- El perfil `WEB` no aporta candidatos.
- `n` se queda sin transformar: `js_solver.rs:82-99` ignora el error (`if let Ok(n_out)`) y devuelve la URL original como éxito, así que YouTube aplica su limitación de velocidad o responde 403 más adelante, sin diagnóstico.

La prueba `js_solver.rs:341-345` usa una cadena sin escapar y consagra el comportamiento erróneo, por eso CI pasa.

Corrección: extraer el hash con `/s/player/([0-9a-f]{8})/` tolerando `\/`, construir `https://www.youtube.com/s/player/{hash}/player_ias.vflset/en_US/base.js`, comprobar `error_for_status()` y que el cuerpo contenga los marcadores esperados antes de cachearlo; y propagar el fallo de `n` en lugar de silenciarlo.

### 2.3. `yt-dlp` puede colgar la resolución de audio

`crates/gyrotube-core/src/audio_streamer/mod.rs:675-677` lanza el proceso con `stdout` y `stderr` en tubería; solo se lee `stdout` (`mod.rs:680-683`). El `Child` vive hasta el final de la tarea, así que el extremo de lectura de `stderr` permanece abierto y nunca se consume: cuando `yt-dlp` escriba lo suficiente para llenar el búfer (especialmente pequeño en Windows), el proceso se bloquea, deja de producir `stdout` y `stdout.read().await` (`mod.rs:719`) queda pendiente para siempre.

La espera del primer bloque (`mod.rs:786` → `wait_until_initial_chunk_ready`, `mod.rs:808-826`) no tiene timeout, y `child.wait()` (`mod.rs:742`) tampoco. La petición de reproducción no termina nunca y el `in_flight` retiene el trabajo de esa pista.

Corrección: `stderr(Stdio::null())` o drenarlo en una tarea aparte, y envolver toda la operación en `tokio::time::timeout` (20-30 s) que aborte el hijo y publique `error` en el canal para que la espera retorne.

### 2.4. Un `seek` a zona no descargada mata la pista

`crates/gyrotube-core/src/native_audio/progressive_reader.rs:104-120` acepta cualquier posición sin compararla con `written`. El siguiente `read` (`progressive_reader.rs:84`) llama a `wait_for_offset(pos + 1)`, que espera hasta `MAX_WAIT_FOR_DATA` = 15 s (`progressive_reader.rs:14`, `:45-72`) y devuelve `TimedOut`. Ese error sube por `format.next_packet` y en `crates/gyrotube-core/src/native_audio/deck.rs:618-623` se trata como fatal: se guarda en `error`, se marca `eof` y la pista muere sin reintento.

Se dispara al reanudar una pista guardada en una posición superior a lo descargado, al arrastrar la barra hacia delante y, si el `moov` está al final del archivo, durante el propio `probe` inicial.

Corrección: en `Seek`, limitar el destino a `written` (o devolver `InvalidInput` para que `format.seek` falle de forma recuperable); en `wait_for_offset`, añadir un contador de generación para poder cancelar la espera con un segundo `seek`; y en el bucle del decoder tratar `TimedOut`/`Interrupted` como reintentables.

---

## 3. P1 — bugs probables y riesgos serios

### 3.1. Streaming (`crates/gyrotube-core/src/audio_streamer/`)

**Desbordamiento de `u64` con rangos invertidos.** `http.rs:509-519` acepta `bytes=A-B` sin exigir `B >= A`; `http.rs:394-395` calcula `end - start + 1`. Con `bytes=100-50` y total conocido: panic de la tarea en dev (overflow checks), y en release un `Content-Length` de ~18 EB con cero bytes enviados. La rama `/proxy` sí valida (`http.rs:269`), la de `/stream` no. También `start + 1024 * 1024` (`http.rs:403`) desborda cerca de `u64::MAX`.

**`Content-Length` inventado cuando no se conoce el total.** `http.rs:402-411` fabrica `synth_total = max(32 MiB, start + 1 MiB)` y anuncia `Content-Range: bytes start-(synth-1)/synth`. El cuerpo termina cuando el escritor acaba (`http.rs:473-475`), así que el reproductor recibe menos bytes de los prometidos (`ERR_CONTENT_LENGTH_MISMATCH`). Es el caso normal del camino `start_ytdlp_pipe_stream`, donde `total_bytes` queda en `None` (`mod.rs:729`).

**Copia final no atómica y sin comprobar.** `mod.rs:767-771` copia el staging sobre `streams/{id}.ytdlp.{ext}` directamente y descarta el `Result` (`let _ =`). Un fallo de disco o un lector concurrente deja un fichero parcial que `audio_cache::find` acepta sin verificar tamaño, y se sirve como pista completa hasta la evicción. La comprobación de "descarga limpia" (`mod.rs:748-754`) tampoco compara `written` con el total cuando este es `None`.

**Refresco de URL a mitad de canción sin validar identidad.** `mod.rs:526-534` descarta el `total_bytes` del `StreamInfo` refrescado y sigue escribiendo desde el offset anterior. El selector de formato (`ytdlp.rs:144-147`) puede devolver otro itag con otro tamaño: se empalman bytes de otro flujo y, si el nuevo total es mayor, el archivo se marca completo y se cachea truncado.

**Staging huérfano.** El `TempDir` se crea dentro de `streams/` y se libera 600 s después (`mod.rs:773-777`), no al terminar la copia; `audio_cache::trim` no contabiliza subdirectorios, así que esas copias no cuentan para el límite de 1 GiB y sobreviven a cierres abruptos.

**Cabeceras y escritura sin deadline.** `http.rs:164-203` aplica un timeout de 5 s por línea (hasta 64 líneas, ~320 s por conexión) y comprueba el límite de longitud después de leer la línea completa. `http.rs:446-480` escribe el cuerpo sin timeout: un cliente que deja de leer retiene la tarea, el descriptor y la sesión. No hay límite de conexiones simultáneas.

**TLS solo con roots de `webpki`.** `crates/gyrotube-core/src/tls.rs:17-24` ignora el almacén del sistema; en redes con inspección TLS (empresa, antivirus) fallan todas las conexiones. `.expect(...)` en `tls.rs:22` convierte un fallo de configuración en panic.

### 3.2. Audio nativo (`crates/gyrotube-core/src/native_audio/`)

**Trabajo no determinista dentro del callback de `cpal`.** `mod.rs:952-956` toma un `Mutex` global y ejecuta ahí `drain_cmds()` y todo `render_frames`; las retiradas de deck hacen `retire_tx.send(...)` desde el callback (`mod.rs:186`, `:206`, `:248`, `:251`), y `active_buf.resize()` puede asignar. El hilo se eleva a `THREAD_PRIORITY_TIME_CRITICAL` (`mod.rs:105`) y en el primer callback se llama `LoadLibraryA` (`mod.rs:78`). Es la receta de la inversión de prioridad: clics y cortes cuando el hilo normal que tiene el lock se adelanta.

**Posición no atómica tras un `seek`.** `deck.rs:357-365` fija `base_position_ms` y `played_frames` antes de que el decoder actúe; si `format.seek` falla (`deck.rs:569-589`) no se restaura la base, así que la UI informa del destino mientras suena otra región. Dos seeks solapados se pisan.

**El crossfade avanza aunque el deck entrante no suene.** La puerta de entrada solo exige 20 ms de colchón (`mod.rs:316`) y el bucle incrementa `frames_elapsed` sin comprobar `act_frames > 0` (`mod.rs:407`): si el entrante entra en underrun, el fundido se consume en silencio. Además la suma de ganancias en el punto medio puede llegar a ~1.41 y el limitador solo actúa con EQ o normalización activas (`dsp.rs:256-272`).

**El pin de caché no dura lo que la reproducción.** El pin es un `Weak<LocalAudio>` (`audio_cache.rs:30-41`, `:59-69`) y `trim` borra cualquier fichero sin referencia fuerte. El motor nativo guarda solo `file_path` (`deck.rs:294-296`, `commands/audio.rs:256-259`), así que el único tenedor es el `StreamInfo` de la caché en memoria, que se purga por TTL o por `cancel_stale_streams`. Al desaparecer, el fichero en uso se vuelve evictable; `commands/audio.rs:35-37` solo conserva el último `Arc` resuelto y nunca lo libera.

**Detalles de DSP.** Los biquads no protegen denormales ni se resetean al cambiar coeficientes (`dsp.rs:133-141`, `:188-211`): con señales a cero cada multiplicación con subnormales cuesta decenas de ciclos dentro del callback, y activar la EQ produce clic. El resampler Hermite (`deck.rs:92-98`) no filtra al bajar de tasa: aliasing audible en 48 kHz → 44.1 kHz.

### 3.3. InnerTube y catálogo

**Fallos HTTP degradados a texto.** `innertube/mod.rs:261-268` y `player.rs:146-156` convierten 403/429 en `String`; nadie interpreta el código, no hay backoff ni `Retry-After` ni renovación de `visitorData`, y `backend/streaming.rs:467-517` barre 6 perfiles × 2 intentos amplificando el rate-limit.

**Playlists truncadas.** `innertube/browse.rs:45-74`: `continuation.take()` consume el token, el `break` de `browse.rs:56` deja más páginas sin pedir y `browse.rs:72-74` marca `exhausted = true` igualmente. Las playlists largas se importan solo con la primera página y se presentan como completas.

**Contadores en español mal parseados.** `innertube/parsers/mod.rs:53-82` elimina la coma antes de trocear: `"1,2 M de reproducciones"` → `"12 m de"` → token `"12"` → devuelve **12** (y `"1.2 M"` devuelve 1). Vistas y suscriptores erróneos por órdenes de magnitud.

**`signatureCipher` ignorado en vídeo.** `player.rs:368` solo acepta `url`, a diferencia del camino de audio: los vídeos servidos solo con URL cifrada no producen candidato.

**Cuerpos sin límite.** `mod.rs:203-216` y `js_solver.rs:143-159` bufferizan la respuesta completa sin comprobar `Content-Length` ni imponer tope.

### 3.4. Backend de servicios (`crates/gyrotube-core/src/backend/`)

**Emparejamiento de Spotify demasiado laxo.** `spotify.rs:165-214` suma 35 por artista y 35 por ser pista de estudio, y el umbral es 30 (`spotify.rs:291`). Un candidato con el artista exacto y el título equivocado ya puntúa 35 y se acepta; con duración parecida llega a 60. La importación es automática, sin confirmación por pista.

**Panic con títulos Unicode.** `lyrics.rs:487-490` busca `" feat."` sobre `out.to_lowercase()` y trunca `out` con ese índice. Caracteres que encogen al pasar a minúsculas (`ẞ` U+1E9E, `Ω` U+2126, `Å` U+212B) desplazan los offsets y `String::truncate` entra en panic por `is_char_boundary`. Se ejecuta para cada título en `fetch_synced_lyrics`, `fetch_lyrics_sources` y `fetch_animated_cover`.

**Privacidad de letras.** Cada cambio de pista dispara 6-9 peticiones a `boidu.dev`, dos mirrors de `prjktla.my.id`/`binimum.org` y `lrclib.net` con título, artista, álbum y duración, aunque el panel de letras esté cerrado (`backend/lyrics.rs:36-176`), sin caché ni ajuste de consentimiento. Contradice el "privacy-first" del README frente a SponsorBlock, scrobbling y traducción, que sí son opt-in.

**Verificación music-only incompleta.** `backend/parsers.rs:32-44` solo compara `id` y `unavailable`, sin mirar el tipo; `classify_video_type` colapsa OMV y UGC en `Video` y convierte `Unknown` en `Track`. El único consumidor en producción es `/api/audio` de Jam (`jam.rs:278`), que sirve audio al invitado: un vídeo corriente que aparezca en `RDAMVM<id>` pasa el filtro.

**Otros.** El fallback de Home se cachea etiquetado con el país pedido (`catalog.rs:47-99`); una respuesta 2xx no parseable en traducción se interpreta como "ya está en el idioma" (`translate.rs:288-301`); LRCLIB acepta candidatos sin título/artista y con duración desconocida (`lyrics.rs:139-155`); Last.fm reporta éxito aunque el scrobble tenga `accepted: 0` (`scrobble.rs:405-409`); TTML pierde el texto fuera de los `<span>` y las palabras sin `begin` (`lyrics_word.rs:142-154`).

### 3.5. SPIN App-a-App

**El `kick` no revoca el ticket.** `spin_remote.rs:588-599` y `:641-645`: el token se genera una vez por sesión y el handshake lo vuelve a aceptar (`:886-893`). El invitado expulsado se reconecta al instante y el anfitrión no puede revocarlo sin cerrar la sala.

**El roster puede exceder `MAX_FRAME`.** Con `MAX_AVATAR_LEN` de 64 000 bytes y hasta 16 invitados, el roster serializado supera el límite de 524 288 bytes; `write_frame` falla y `serve_guest` corta la conexión, así que un invitado con el ticket puede provocar desconexiones en cadena.

**Slots ocupados sin autenticar.** `MAX_GUESTS` se comprueba antes de validar el token (`spin_remote.rs:684-694`): 16 conexiones sin token bloquean la entrada a invitados legítimos durante los timeouts de handshake.

**Sincronización con reloj de pared.** `position_at` (`spin_remote.rs:118-126`) usa `SystemTime`; un salto de reloj o una suspensión desplazan la posición. `set_allow_controls`/`set_host_profile` re-sellan `sent_at_ms` sin avanzar `position_secs`, lo que retrocede la posición derivada.

**`seek` sin cota superior.** `spin_remote.rs:1122-1134` y `commands/spin.rs:266-274` solo validan `is_finite()` y `>= 0`: un invitado con controles envía `1e300` y la UI del anfitrión muestra una posición imposible.

**Pistas de invitado sin verificar.** `spin_remote.rs:1074-1103` convierte el JSON del invitado en `Track` (título, artista, `cover_url`, `id`) y lo encola sin `verify_music_track` ni `validate_video_id`. Un invitado puede falsear metadatos y apuntar `cover_url` a un servidor propio que cargarán todos los clientes.

### 3.6. Shell Tauri

**Carrera al abrir sala remota.** `commands/spin.rs:142-174`: se comprueba `spin.server.is_some()` bajo el lock, se suelta durante `HostPublisher::new(...).await` (hasta 6 s) y no se revalida al recuperar el lock. Mientras tanto `spin_start_local` ve `Idle` y abre el servidor LAN: quedan los dos modos activos.

**Discord RPC puede quedarse bloqueado en Windows.** `discord_rpc.rs:144-166` lee la respuesta con `read_exact` sobre un `File` de named pipe (`discord_rpc.rs:131-142`), que no admite timeouts. Si Discord deja de responder, el hilo de RPC queda colgado, el canal `mpsc` es ilimitado (`discord_rpc.rs:39`) y los payloads se acumulan. En Unix sí se fijan timeouts de 2 s.

**Cierre con `sleep`.** `lib.rs:382-399` duerme 250 ms en el hilo principal dentro de `RunEvent::Exit` para dar tiempo al apagado de SPIN.

**Instancia única con carrera.** `single_instance.rs:58` elimina el socket antes de enlazar (Unix) y `single_instance.rs:84-89` escribe el fichero de puerto sin exclusión (Windows): dos instancias simultáneas pueden quedar vivas.

**Log de URLs firmadas.** `commands/audio.rs:31-34` y `:54-57` escriben en `stderr` la URL completa del CDN, con id de vídeo y caducidad.

**MainActivity/Android.** El último commit eliminó la solicitud de foco de audio, pero `PlaybackForegroundService.kt:273-283` conserva `abandonAudioFocus()` y todo el listener (`:62-104`) con `hasAudioFocus` e `isDucked`: código muerto y comportamiento inconsistente (Gyro ya no pausa ni atenúa ante llamadas, y no cede el foco a otras apps).

---

## 4. P2 — mejoras y deuda

- `commands/spin.rs:31-73`: `spin_status` regenera el QR en cada llamada (trabajo de CPU en un poll frecuente).
- `commands/spin.rs:387-424`: `publish` bajo el `Mutex` de SPIN (hoy no bloquea porque usa `watch`, pero es frágil).
- `audio_streamer/http.rs:164-203`: límite de cabeceras aplicado después de leer; sin límite global por conexión.
- `audio_streamer/mod.rs:582-592` y `:767-777`: `TempDir` retenido 600 s tras terminar.
- `native_audio/mod.rs:167-212`, `:247-259`: `Load`/`Stop` cortan en seco (clic al saltar durante un fundido).
- `native_audio/mod.rs:316`: colchón de entrada de 20 ms, insuficiente para material progresivo.
- `native_audio/deck.rs:92-98`: resampler sin paso bajo previo a la decimación.
- `backend/lyrics.rs:139-155`: candidatos LRCLIB incompletos aceptados como coincidencia perfecta.
- `backend/animated_cover.rs:72-119`: clave por álbum, `None` negativo sin TTL y `clear()` total al llegar a 128.
- `backend/catalog.rs:47-99`: fallback global cacheado bajo el país solicitado.
- `innertube/js_solver.rs:263-289`: se inyecta un solo helper; los auxiliares definidos como `function X(` o `X=function` no se detectan.
- `innertube/js_solver.rs:296-297`: corte por bytes en `base_js` sin comprobar límite de carácter.
- `innertube/parsers/mod.rs:273` vs `parsers/track.rs:479-484`: detección de vistas inconsistente entre parsers (español).
- `tls.rs:17-24`: añadir `rustls-native-certs` y sustituir el `expect`.

---

## 5. Lo que está bien (verificado)

- **Persistencia atómica** real: `tempfile` en el directorio destino, `sync_all()`, `persist()` y `fsync` del directorio en Unix (`models.rs:425-463`), con preservación del archivo dañado antes de sustituirlo.
- **Servidor loopback** con CORS restringido a orígenes Tauri y loopback, `Vary: Origin`, `416` con `Content-Range: bytes */total`, validación de `Content-Range` por bloque y verificación del último byte (`http.rs:129-150`, `:385-400`, `ytdlp.rs:66-122`).
- **Sin `{@html}` ni `innerHTML`** en la UI (búsqueda vacía sobre `apps/tauri/ui/src`), y capacidades Tauri mínimas (`capabilities/default.json`: solo `core:default` y controles de ventana).
- **Validación de IDs** de 11 caracteres `[A-Za-z0-9_-]` antes de tocar disco o red (`backend/parsers.rs:46-56`).
- **Tests de comportamiento** de calidad en `audio_streamer/tests.rs`, `spin_remote.rs`, `audio_cache.rs` y `models.rs`; 104 pasan con las features de escritorio.
- **Linter limpio**: clippy sin avisos con todas las features.

---

## 6. Plan de acción sugerido

**Fase 1 — P0 (1-2 días).**
1. Token + cookie + `Origin` en JAM; dejar de exponer IPs.
2. Arreglar `extract_base_js_url` y el test; propagar el error de `n`.
3. Drenar `stderr` de `yt-dlp` y añadir timeout a la resolución.
4. Limitar el `seek` a `written` y hacer recuperable el `TimedOut`.

**Fase 2 — P1 de datos y reproducción.**
5. Validar rangos y no inventar `Content-Length`; copia atómica a caché; validar total al refrescar URL.
6. Revocar tickets en `kick`, limitar avatares/roster, acotar `seek` remoto y verificar pistas de invitado en el anfitrión.
7. Endurecer el emparejamiento de Spotify y el `truncate` de letras.
8. Fijar el `Arc<LocalAudio>` en el deck mientras la pista suena.

**Fase 3 — calidad y proceso.**
9. Sacar el trabajo no determinista del callback de `cpal` (cola SPSC + sin asignaciones).
10. Añadir caché y ajuste de consentimiento para letras.
11. CI: ejecutar `cargo test -p gyrotube-core --lib --features native-audio,js-solver` y `cargo clippy --workspace --all-targets --features native-audio,js-solver`; hoy `native_audio` y el solucionador JS no se compilan nunca en integración.
12. Actualizar `docs/DESIGN.en.md` (token de JAM, estado real del perfil `WEB`).

---

## 7. Estado de las correcciones (rama `fix/p0-audit`)

Los cuatro P0 están corregidos y cubiertos por pruebas.

| P0 | Estado | Cambio |
| :--- | :--- | :--- |
| 1. JAM sin autenticación | Corregido | Token de sesión de 24 bytes en la URL del QR. La página se sirve directamente en `/?t=<token>` e incrusta el token para que sus llamadas `/api/*?t=…` funcionen aunque el navegador móvil descarte cookies; además se deja una cookie `HttpOnly; SameSite=Lax` (12 h) como comodidad. Toda la API exige token o cookie (401 sin ninguna de las dos). Los `POST` exigen `Origin` igual al `Host` (o `Sec-Fetch-Site: same-origin`) y `Content-Type: application/json` (403 en caso contrario). Los invitados se etiquetan con un identificador opaco (`Invitado N`) en lugar de su IP, que ya no se publica en `/api/state`. 9 pruebas, incluida una de extremo a extremo con servidor real. |
| 2. Solucionador JS sin `base.js` | Corregido (alcance delimitado) | `extract_base_js_url` reconoce las barras escapadas del `iframe_api` real y construye la ruta `player_ias.vflset/.../base.js`. La descarga valida estado HTTP, tamaño y presencia de marcadores antes de cachear; el fallo de `n` deja de ser silencioso. Verificado en vivo contra YouTube: URL válida y `base.js` descargable. El test que consagraba el comportamiento erróneo se sustituyó por pruebas del formato escapado y del solucionador con un `base.js` sintético. |
| 3. `yt-dlp` colgable | Corregido | `stderr` se drena en una tarea con cola acotada de 8 KiB (se incluye en el mensaje de error), la espera del primer bloque tiene timeout de 30 s, la salida del proceso 15 s, y al vencer se aborta la tarea (`kill_on_drop` mata el hijo y libera el staging). La copia final a caché ahora es atómica (`.part` + `rename`) y registra el error en lugar de descartarlo. |
| 4. `seek` fatal en zona no descargada | Corregido | El lector progresivo ya no espera 15 s ni devuelve `TimedOut`: espera de forma indefinida pero cancelable por `stop` o por un `seek` nuevo (contador de generación), y detecta el canal cerrado. El deck reintenta los errores recuperables (`Interrupted`/`TimedOut`/`WouldBlock`) con límite, en lugar de matar la pista, y si el `seek` inicial falla la posición base vuelve a 0 para no mentir en la UI. 3 pruebas nuevas del lector. |

### Hallazgo nuevo durante la verificación

El `base.js` que sirve YouTube hoy (`65ba00d2`, 3,1 MB) ya **no contiene** los patrones clásicos que busca el solucionador: `enhanced_except_` aparece 0 veces, `a=a.split("")` no aparece como tal y `nsig` solo existe como nombre de métrica. Por tanto, incluso con la extracción corregida, el perfil `WEB` no puede descifrar `signatureCipher` ni transformar `n`; sigue dependiendo de formatos con URL directa y, en escritorio, del respaldo `yt-dlp`. Arreglarlo requiere portar la heurística de extracción de funciones de un reproductor como `yt-dlp`, que es un trabajo aparte.

### Corregido después, al verificar las letras

`strip_lyrics_query_noise` buscaba `" feat."` sobre `to_lowercase()` y truncaba la cadena original con ese índice: bastaba un título con `ẞ`, `Ω` o `ẞ` antes de ` feat.` para tumbar la tarea con `is_char_boundary`. Reproducido con un título real y corregido con una búsqueda ASCII sin cambios de longitud, más una prueba de regresión con cuatro casos Unicode.

Al ejecutar el pipeline contra cuatro canciones reales (inglés, coreano, español y japonés) las fuentes responden en 0,9-3 s con 6 opciones por pista, todas con tiempos monótonos y dentro de la duración, palabras en todas las líneas de las fuentes `Word` y romanización completa en japonés. Quedan dos mejoras de calidad, no fallos: las fuentes `lyricsplus` y `binilyrics` incluyen los créditos de composición como primera línea, y no hay caché de letras (repetir una pista vuelve a hacer ~6 peticiones, 250-640 ms).


### Verificación ejecutada

- `cargo clippy -p gyrotube-core --features native-audio,js-solver --all-targets`: 0 avisos.
- `cargo clippy --workspace --all-targets`: 0 avisos.
- `cargo test -p gyrotube-core --features native-audio,js-solver`: 115 pasan, 0 fallan, 6 ignoradas.
- `cargo test -p gyrotube-core --lib` (perfil de CI): 96 pasan.
- `cargo check --workspace --all-targets`: limpio.

