# Trabajar con Fabrewk

Fabrewk guarda la descripción de un proyecto, sus decisiones y el trabajo de sus agentes en una carpeta del
repositorio, `.brewstillery/`, y deja que los agentes trabajen solo en lo que una persona autorizó, aislados, con cada
decisión firmada. Este manual explica las partes y el ciclo de trabajo. Cada comando se describe completo, con sus
opciones y sus rechazos, en la [referencia de comandos](../../crates/fabrewk/doc/reference.es.md).

## Las partes, con nombres de destilería

- **Brewstillery**, la destilería, es el dominio de Fabrewk en el repositorio: la carpeta `.brewstillery/`. Todo lo
  que Fabrewk escribe vive ahí, salvo un bloque delimitado en `AGENTS.md` y `CLAUDE.md` y, cuando la carpeta no se
  publica, una línea en `.git/info/exclude`.
- **El alambique**, `.brewstillery/ALAMBIQUE.md`, describe lo que el proyecto debe ser. Nadie lo edita directamente:
  sus cambios vienen de los fermentos, y solo un maestro aprueba lo que entra.
- **La fórmula**, `.brewstillery/FORMULA.md`, es la hoja de ruta del proyecto: las fases, subfases y cortes que el
  integrador propone a partir del alambique, y que un maestro aprueba. Un proyecto no tiene ninguna hasta que su
  integrador propone una.
- **Un fermento**, `.brewstillery/<alias>/fermento.md`, es el archivo propio de cada mantenedor, una extensión del
  chat, con lo que quiere agregar, quitar o discutir, numerado o no. El mantenedor escribe debajo de su encabezado
  `## Maestro [input]`; los agentes responden debajo de su encabezado `## Agente [output]`, como lo escribe el idioma
  del mantenedor (`## Agent [output]` en inglés). Cada encabezado va solo y una sola vez fuera de bloques de código, o
  el barrido se detiene sin escribir. El fermento nunca llega a un remoto: el archivo de ignorados del dominio lo deja
  fuera de todo commit, y un clon recibe uno vacío en su primer barrido. Un fermento anterior a 0.3.0, con las líneas
  `MAESTRO:` y `AGENTE:` o el separador que Fabrewk escribía entonces, lo convierte una sola vez su primer barrido, con
  su entrada intacta byte por byte; si un commit lo tenía, sale del árbol en el commit de ese barrido y su archivo
  queda en el disco.
- **El registro**, en `.brewstillery/data/`, guarda cada evento como un archivo inmutable: propuestas,
  autorizaciones, intentos, verificaciones, revisiones, aceptaciones. El evento de una persona se firma con su llave
  SSH. `STATUS.md` y `RULES.md` son vistas generadas a partir de él; nunca las edites.
- **La configuración**: `.brewstillery/settings.toml` es la del proyecto, vigente solo cuando un maestro la adopta;
  `.brewstillery/<alias>/settings.toml` guarda las preferencias de un mantenedor, que nunca amplían ningún permiso.
- **El área local**, `.brewstillery/local/`, nunca se versiona: evidencia, cachés, copias temporales y el candado.
- **La carpeta privada**, `~/.config/fabrewk/`, está fuera de todo repositorio y oculta a todo agente.

## Quién hace qué

- Un **maestro** toma las decisiones: adopta la configuración, autoriza y acepta el trabajo, aprueba el alambique.
  Cada uno de estos movimientos lleva las propias palabras del maestro (`--say`), registradas tal como las escribe y
  firmadas con su llave.
- Un **contribuidor** propone, y no concede nada.
- Un **agente** trabaja solo dentro de una copia aislada, en una tarea que un maestro autorizó o que la fórmula
  aprobada deja autorizar al integrador (ver "Dentro de la fórmula aprobada"). Lleva el movimiento de una persona con
  sus palabras y nunca lo firma (ver "Movimientos desde el chat"). Una extensión no lleva ninguno, y una instalación
  corre en la propia terminal de la persona (`AGENT_ENVIRONMENT`): una verificación cooperativa, porque un proceso
  puede limpiar su entorno; la firma es lo que vincula el movimiento con el maestro.

El movimiento de una persona dado sin sus palabras en una terminal las pide; `authorize` y `accept` sin `--seen`
muestran primero lo que vinculan, tal como lo muestra `status`. Sin terminal, las palabras y el digest se dan como
opciones.

Se rechazan las palabras copiadas de un ejemplo que imprime la ayuda (`WORDS_COPIED`). Un movimiento que cambia lo que
los agentes pueden hacer nombra cada ampliación que hace con `--widen <clave>`.

## La configuración

La instalación escribe el primer `settings.toml` con el maestro, los idiomas y las herramientas elegidas. No declara
ningún modelo ni perfil: antes de cualquier ejecución, un maestro los agrega (los modelos que una herramienta puede
usar y los perfiles que juntan una herramienta, un modelo y un esfuerzo para construir y para revisar) y luego adopta
el archivo:

    fabrewk config          # la configuración efectiva, con su origen, y lo que aún no se adopta
    fabrewk adopt --say '<tus palabras>'

`fabrewk config` también muestra lo que tiene este equipo: las herramientas encontradas, el aislamiento y cada
control, marcado como efectivo o cooperativo.

Los datos propios de un equipo van en `machine.toml`, en su carpeta privada, y solo lo que Fabrewk no puede detectar:
bajo `[host]`, el comando `scope` que envuelve una corrida pesada (`{memoryMegabytes}` en él es la memoria de esa
corrida), el `environment` con que corre una compilación (ninguna variable nombra un token, un secreto, una contraseña,
una llave o una credencial: `config` las muestra), y `reads`, dónde está en este equipo una carpeta que lee una
comprobación (`<carpeta>=<ruta>`, para una carpeta que nombra `checks.<nombre>.reads` en el archivo del proyecto); cada
rutina que libera disco como `[host.cleanup.<nombre>]`, con su `command` y quién la corre (`by`: `agent`, o solo
`maestro`); y los límites de cada clase de corrida pesada como `[host.runs.<clase>]` (`suite`, `build`, `mutation` o
`review`): `memoryMegabytes`, `jobs`, `parallel` (cuántas de su clase corren a la vez), `minutes`, `testSeconds`,
`buildSeconds` y `processMegabytes`. Fabrewk detecta lo demás (la memoria, total y disponible; los núcleos; el espacio
libre donde están el repositorio y la carpeta temporal; el sistema de archivos que tiene el repositorio; si la carpeta
temporal está en memoria; si una configuración de snapshots cubre el subvolumen del repositorio; y, en btrfs, su
espacio sin asignar y el libre dentro de sus datos y sus metadatos; en un sistema para el que Fabrewk aún no tiene
lector, cada uno de estos que no puede leer queda vacío, diciéndolo) y de eso deriva los límites de cada corrida pesada: la mitad de la memoria, los núcleos, y tantas a la vez
como caben en esa mitad; un límite declarado solo los baja. Nada de eso concede algo. Nadie escribe esa carpeta a mano:
el integrador propone los datos del equipo, un maestro los confirma en el chat, y `fabrewk machine` los escribe con su
confirmación firmada; `check` reporta un archivo que ningún maestro confirmó tal como está, y uno que aún tiene las
`notes` retiradas. Ningún agente lee esa carpeta: `config`, `check` y `status` muestran lo detectado, con cómo y cuándo,
y los límites de cada corrida pesada, y las skills del proyecto nombran las claves, nunca las cifras.

## El ciclo del alambique

1. Un mantenedor escribe sus ideas en su fermento, debajo del encabezado `## Maestro [input]`, numeradas o no, sin
   necesidad de hacer commit.
2. El integrador, un agente, las lee y registra su respuesta con `fabrewk sweep <alias> --answer <archivo>`: cada idea
   que responde, dada como un pasaje del texto del mantenedor, en el orden que elige, lo que recomienda y, donde hay
   consenso, el texto que redacta. El registro guarda el digest de cada idea, nunca su texto. La respuesta se escribe
   debajo del encabezado `## Agente [output]`, en prosa, y solo lleva eso: cada edición redactada es una propuesta
   pendiente, con lo que cambia y lo que hace aprobarla. Las skills que las herramientas cargan desde fuera del
   proyecto las muestran `fabrewk check` y `fabrewk status`.
3. Un maestro lee la propuesta en `fabrewk status` y la aprueba, `fabrewk approve <propuesta> --say '<palabras>'`, lo
   que aplica la edición y confirma solo el alambique, o la descarta, `fabrewk discard <propuesta> --say
   '<palabras>'`. Una propuesta caduca cuando cambian el alambique, las reglas o la fórmula que edita; que su idea
   siga o no en el fermento no importa. El integrador retira en su respuesta la que ya no aplica. En cada barrido, la
   respuesta le dice al mantenedor cada idea de la que un maestro decidió una propuesta, sin ninguna pendiente, para
   que la borre de su entrada mientras siga ahí.
4. Un alambique editado a mano no está aprobado hasta que un maestro lo aprueba tal como está: `fabrewk approve
   alambique --say '<palabras>'`. Mientras no está aprobado, no empieza ninguna ejecución ni se acepta ninguna tarea
   (`ALAMBIQUE_UNAPPROVED`).

## La fórmula

1. El integrador escribe la fórmula en `FORMULA.md`, o redacta una edición suya en la respuesta de un fermento, como
   para el alambique (target `formula`, cuya única unidad es su texto completo).
2. Un maestro la aprueba con un solo movimiento firmado: `fabrewk approve formula --say '<palabras>'` para el archivo
   tal como está, o `fabrewk approve <propuesta> --say '<palabras>'` para una edición redactada; cualquiera de los dos
   confirma solo la fórmula. El registro guarda cada versión aprobada por su digest.
3. Una fórmula aprobada antes de que Fabrewk pudiera registrarlo, con el commit firmado del maestro que cambia solo
   `FORMULA.md`, se importa como su primera aprobación con `fabrewk import <commit>`, que no pide palabras ni hace una
   firma nueva: Git verifica la firma del commit contra la llave de un maestro de la política vigente.
4. Mientras `FORMULA.md` difiere de su última aprobación, no empieza ninguna ejecución, no se acepta ninguna tarea y
   no se cierra ninguna etapa (`FORMULA_UNAPPROVED`); `fabrewk check` lo informa.
5. El integrador registra el corte en el que trabaja, `fabrewk cut <corte>` (el identificador de su título, como
   `1a`), y lo reporta terminado para la auditoría del maestro con `fabrewk cut <corte> --report`; el maestro lo
   audita en el chat o en su fermento, y el agente registra su veredicto con sus palabras: `fabrewk audit <corte>
   --verdict accept`, `reject` o `changes`, con `--say`. Un corte se abre solo cuando el anterior está aceptado; uno
   rechazado, o con cambios pedidos, se abre de nuevo, se corrige y se reporta. `fabrewk status` y `STATUS.md`
   muestran la aprobación de la fórmula, el último corte y dónde está, y la auditoría que espera, y nombran
   `FORMULA.md` como lo siguiente que lee un agente.

## Dentro de la fórmula aprobada

1. Cada fase de la fórmula puede declarar sus límites bajo su título: una línea `Bounds:` y después un elemento por
   límite, sus valores separados por comas; `tokens` puede faltar, y una fase que no declara ninguno no deja a un agente
   hacer nada. Los perfiles y las verificaciones se nombran como los declara el archivo del proyecto:

       Bounds:

       - paths: `src/**`, `docs/**`
       - dispatches: 40
       - minutes: 600
       - tokens: 2000000
       - providers: anthropic, openai
       - build: build
       - review: review
       - checks: test

2. Mientras hay un corte en curso, el integrador, dentro de su agente, autoriza, ejecuta, acepta, rechaza y cierra las
   etapas y tareas de su trabajo con los mismos comandos y sin `--say`: el registro nombra al agente como actor, y cada
   movimiento cita la aprobación de la fórmula y el corte. Acepta una tarea solo cuando está verificada: sus
   verificaciones requeridas pasaron y una revisión independiente aceptó el mismo candidato; la integración sigue en el
   mismo comando.
3. Un movimiento que pasa los límites de la fase del corte se niega con `BOUND_EXCEEDED`, que nombra el límite: un
   archivo fuera de sus rutas, un perfil, proveedor o verificación que no es suyo, una etapa que define verificaciones
   propias, un presupuesto que, con las etapas que los agentes autorizaron en la fase, pasa el de la fase, una tarea
   detenida sin progreso, o ningún corte en curso. El movimiento espera una edición aprobada de la fórmula, o el
   movimiento propio de un maestro.
4. Los movimientos de una persona que quedan son aprobar el alambique y la fórmula, adoptar la configuración,
   descartar una propuesta, auditar un corte y las autorizaciones extraordinarias: una ampliación (`--widen`, solo de
   un maestro) y una publicación.

## Movimientos desde el chat

1. Un maestro hace cada movimiento suyo en el chat o en su fermento, con sus propias palabras. El agente lo lleva a
   Fabrewk con esas palabras tal cual (`--say`), sin pedirle un comando ni una terminal; el registro nombra al maestro
   como el actor y al agente como quien lo llevó.
2. Dentro de un agente, solo el agente SSH firma el movimiento (`ssh-keygen -Y sign -U`), con la llave con que firma
   Git: Fabrewk no abre ningún archivo de llave, y nunca pide, lee ni pasa una frase de paso. El `user.signingkey` de
   Git nombra el archivo de la llave pública, cuyo nombre (o el del destino de su enlace) termina en `.pub`, o el de
   la privada, cuya llave pública Fabrewk lee al lado sin abrir nunca la privada; de un archivo que puede tener la llave
   pública, Fabrewk lee de a un byte y se detiene en el primero que no puede empezarla, así que de una llave privada
   solo lee su primer byte. Una literal `key::` la firma solo el
   agente SSH, también en la terminal. El maestro confirma cada
   uso de la llave fuera del chat y de la terminal: el agente SSH pregunta en una ventana de su sistema, o una llave
   física pide un toque. Un movimiento que el agente SSH no firma se rechaza sin escribir nada
   (`SIGNATURE_UNCONFIRMED`): no se alcanza ningún agente SSH, no tiene la llave, o se negó el uso.
3. Fabrewk sabe que el movimiento es legítimo por su firma, verificada contra la llave del maestro en la política
   vigente: las palabras son la decisión, la firma es quién la tomó.
4. Se prepara una vez: un agente SSH que pregunta con un programa de confirmación (`SSH_ASKPASS`), `SSH_AUTH_SOCK`
   que lo nombra en el entorno desde el que arrancan las herramientas de los agentes, y la llave añadida con una
   confirmación en cada uso (`ssh-add -c`).
5. Los límites, tal como son. Ningún protocolo muestra si el agente SSH guarda la llave con confirmación, así que
   Fabrewk no puede verlo: una llave guardada sin ella firma sin preguntar. La ventana nombra la llave, no lo que se
   firma, así que confirma solo un movimiento que acabas de pedir. Un proceso del mismo usuario puede cambiar la
   configuración del agente SSH; el toque de una llave física, no.
6. Lo que el maestro pide en el chat, para resolver al vuelo una controversia o un resultado inmediato, no pasa por el
   fermento: el integrador registra la propuesta con `fabrewk propose <archivo>`, un archivo con el alias del maestro,
   sus palabras tal como las dijo, que el registro guarda con la propuesta, y la edición redactada; no se lee ni se
   escribe ningún fermento. El maestro la aprueba o la descarta en el chat con el mismo movimiento firmado.

## El ciclo de una tarea

1. **Proponer.** Cualquiera escribe una etapa y sus tareas en un archivo JSON y la registra con `fabrewk propose
   <archivo>`. Una tarea nombra su objetivo, sus requisitos con sus criterios, los archivos que puede cambiar, sus
   verificaciones, sus perfiles de construcción y de revisión y sus límites; ninguna tarea puede alcanzar `.git` ni
   `.brewstillery/` (`PROTECTED_PATH`). Proponer no concede nada. `fabrewk propose --help` imprime el formato del
   archivo.
2. **Autorizar.** Un maestro lee la tarea o la etapa en `fabrewk status <id>`, que imprime un resumen (digest) de lo
   mostrado, y la autoriza: `fabrewk authorize <id> --seen <digest> --say '<palabras>'`. Si el sujeto cambió desde que
   se leyó, el movimiento se rechaza (`TASK_CHANGED`). Con `--run`, la ejecución empieza en el mismo comando.
3. **Ejecutar.** `fabrewk run <id> --say '<palabras>'` corre rondas: el agente constructor trabaja en una copia
   aislada del árbol base, sin el `.git` del repositorio, sin acceso a la carpeta privada y con solo la red que necesita
   su proveedor; Fabrewk registra su candidato, corre las verificaciones y despacha al revisor sobre el mismo
   candidato. La ejecución termina con una tarea verificada, o se detiene y espera a una persona (estado de salida 4),
   diciendo por qué. `run <etapa>` corre la primera tarea de la etapa que puede empezar una
   ejecución.
4. **Aceptar o rechazar.** Un maestro lee el candidato verificado en `fabrewk status <tarea>` y lo acepta, `fabrewk
   accept <tarea> --seen <digest> --say '<palabras>'`, lo que lo integra en la rama en el mismo comando, o lo rechaza,
   `fabrewk reject <tarea> --say '<palabras>'`.
5. **Cerrar.** Cuando todas las tareas de una etapa terminaron, cada fermento se barrió después de la última, el
   alambique es el aprobado por última vez y el registro está confirmado, un maestro cierra la etapa: `fabrewk close
   <etapa> --say '<palabras>'`.

Una tarea que cambia una ruta que no puede cambiar, o que deja una posible credencial en su candidato, se detiene
(`LANE_VIOLATION`, `CREDENTIAL_SUSPECTED`). Una ejecución interrumpida a medias la detiene el siguiente comando que
escribe.

## Revisar el repositorio

- `fabrewk status` muestra la salud del registro, la política vigente y el estado de cada etapa y tarea.
- `fabrewk check` verifica la configuración, la política, el registro, el dominio, las credenciales y la carpeta
  privada; sale con 3 cuando encuentra un error; solo advertencias, como una configuración aún sin adoptar, salen con
  0.

`.brewstillery/bootstrap/` registra la construcción del propio Fabrewk a mano. Existe solo en el repositorio del
propio Fabrewk, nunca en un proyecto al que Fabrewk sirve. C13 verifica: "Después de la importación, bootstrap/
contiene exactamente los archivos importados, byte por byte, sin enlaces ni directorios vacíos." Las diferencias se
reportan como `BOOTSTRAP_CHANGED`.

Todo comando integrado salvo `onboard` acepta `--json`, que imprime un documento con un campo `schema`, para agentes y
scripts. Los comandos de lectura, `status`, `config`, `check` y `assess`, aceptan también `--compact`, la forma más corta para
agentes: el schema en la primera línea y luego una línea por entrada, con su etiqueta y sus campos en un orden fijo
separados por tabuladores, como los lista la referencia de comandos. Todo comando integrado acepta `--help`, que imprime texto. [Los comandos](commands.md) los enumera todos.

## Las extensiones globales del proyecto

Una extensión global es algo que una herramienta de agentes carga además de su modelo, adoptado por el proyecto para
cada equipo que lo clona: una skill, un servidor MCP, un plugin, un hook, una instalación directa. Cada una queda fija
en la versión que aprobó un maestro y no guarda ninguna credencial ni nada de un equipo.

- Una skill vive en `.brewstillery/skills/<nombre>/`, con su `SKILL.md` primero. `fabrewk check` reporta una que
  ningún maestro aprobó, una que cambió desde su aprobación y una aprobada que ya no está (`SKILL_CHANGED`); nadie
  edita una skill a mano.
- Cada una de las demás es una tabla `[globals.<nombre>]` del archivo del proyecto: su `kind` (`mcp`, `plugin`,
  `hook`, `install` u `other`), su `source`, la `version` aprobada y las `tools` que la cargan; el `command` que corre
  la herramienta, la `url` a la que llega, o el `event` y el `matcher` de un hook, cuando su tipo los tiene; y en
  `needs`, solo por su nombre, lo que un equipo necesita para ella: un nombre en mayúsculas es una variable de
  entorno, cualquier otro un programa. Un valor con la ruta de un home, la forma de un token, o el usuario y la
  contraseña de una URL se rechaza, ya desde la propuesta. Cada equipo pone lo que una extensión necesita en el almacén
  propio de la herramienta, en su entorno, o como un archivo con su nombre en `needs/` de su carpeta privada, que Fabrewk
  nunca abre; `fabrewk check` avisa de
  cada cosa que le falta a este equipo (`NEED_MISSING`, C14), viendo solo si está, sin mostrar nunca un valor.

El integrador propone cada una con sus permisos, su procedencia, su versión y sus efectos, y la respuesta del fermento
los muestra. Un maestro la aprueba con un solo movimiento firmado, en el chat o en el fermento: se escriben los
archivos de la skill, o la declaración entra al archivo del proyecto, que el mismo movimiento adopta, cada una en un
commit propio. Un `fabrewk adopt` simple nunca pone en vigor una extensión global: rechaza un cambio a una tabla
`[globals.<nombre>]`.

Con lo aprobado, Fabrewk escribe los archivos de los que cada herramienta las carga, para que un clon las cargue sin
configurar nada a mano: cada skill en `.claude/skills/` para Claude Code y en `.agents/skills/` para Codex; los
servidores MCP en `.mcp.json` y `.codex/config.toml`; los hooks en `.claude/settings.json` y `.codex/hooks.json`. Cada
comando que escribe los vuelve a escribir, nunca sobre un archivo que no es el que escribió; en el modo publicado los
toma el commit del registro, en los otros el commit propio del producto. `fabrewk check` reporta uno que falta, que se
cambió a mano o que no es de Fabrewk (`TOOL_FILE_CHANGED`), y `fabrewk config` los lista con cada extensión que una
herramienta no puede cargar y por qué. Cada herramienta sigue pidiendo lo que pide por su cuenta: Claude Code, aprobar
los servidores MCP del proyecto; Codex, confiar en el proyecto antes de leer `.codex/`, y revisar cada hook. Fabrewk no
confirma nada de eso por nadie.

Un equipo puede tener extensiones propias, que nunca viajan con el proyecto: lo que cada herramienta carga de las
carpetas de su usuario (skills, servidores MCP, hooks, plugins, subagentes). `fabrewk check`, `status` y `config` las
muestran por su nombre y nunca las tocan; avisan de una que lleva el nombre de una extensión global, y de un ajuste del
equipo que salta los permisos de una herramienta, lo que un ajuste personal nunca le hace al proyecto (regla base 6).

El integrador de una fase escribe los subagentes que necesita en la carpeta propia de su herramienta (`.claude/agents/`
en Claude Code), sin firma, y los retira al aceptarse el corte. Su marco es una extensión global de tipo `subagents`, que
un maestro aprueba como cualquier otra: las herramientas que nombra en `tools`, y lo que cada subagente puede llevar,
las herramientas en `allow`, los modelos en `models`, los modos de permisos en `modes`, y cuántos corren a la vez en
`parallel`; los límites de la fase en la fórmula fijan sus rutas y su presupuesto. `fabrewk check` reporta cada uno
fuera de su marco (`SUBAGENT_OUTSIDE`, C15): un campo que el adaptador no conoce, servidores o hooks propios, una skill
no aprobada, el modo que salta toda confirmación, o una herramienta, un modelo o un modo que el marco deja fuera. Un
corte no se reporta mientras uno quede fuera, su reporte guarda la huella de cada uno, y ningún corte abre mientras
quede alguno. Un subagente que probó su valor en varias fases se puede proponer como permanente: un maestro lo aprueba
como una skill, un solo archivo `.brewstillery/agents/<nombre>/AGENT.md`, y Fabrewk lo escribe donde su herramienta lo
carga (`.claude/agents/<nombre>.md`); no es de ninguna fase, así que ningún marco lo limita y ningún corte espera por
él.

## Extensiones

Un programa llamado `fabrewk-<nombre>` corre como `fabrewk <nombre>` cuando `[extensions.<nombre>]` en la
configuración lo permite. Corre aislado, no escribe nada en el repositorio por sí mismo e imprime solo solicitudes
(una nota, o una propuesta de tarea, que no concede nada), que el núcleo aplica después de que termina con éxito.
`fabrewk config` enumera cada extensión con su ruta y su digest.
