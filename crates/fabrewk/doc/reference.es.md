# fabrewk: referencia de comandos

Generada desde la declaración de comandos; lista exactamente los comandos que existen.

## `fabrewk status [<id>] [--json] [--compact]`

Muestra la salud del registro, la política vigente y el estado de cada etapa y tarea.

- `<id>`: Una etapa o una tarea, por su identificador (s-… o t-…): la muestra con sus eventos.
- `--json`: Da la salida como un solo documento JSON con un campo schema.
- `--compact`: Da la salida en la forma compacta para agentes: el schema del documento, luego una línea por entrada, su etiqueta y sus campos separados por tabuladores, como los lista la referencia.
- `--help`: Muestra esta ayuda.

Movimientos que puede causar: ninguno.

Documentos con --json: `fabrewk.status/7`, `fabrewk.subject/4`

Forma compacta (--compact), con la etiqueta y los campos de cada línea; un campo escrito como un punto es la entrada misma, y uno que pasa por * es una lista:

- `fabrewk.status/7` `record`: record mode
- `fabrewk.status/7` `problem`: code path detail run
- `fabrewk.status/7` `policy`: digest pending
- `fabrewk.status/7` `formula`: approved unapproved
- `fabrewk.status/7` `cut`: id reported at audit/verdict
- `fabrewk.status/7` `stage`: id state tasks/*/id
- `fabrewk.status/7` `task`: id state
- `fabrewk.status/7` `waiting`: who what id since
- `fabrewk.status/7` `local`: evidence tmp
- `fabrewk.status/7` `skills`: tool listed names/* shadows/*
- `fabrewk.status/7` `detected`: name value how at why
- `fabrewk.status/7` `limit`: kind name value source detected declared
- `fabrewk.status/7` `next`: .
- `fabrewk.subject/4` `subject`: id subject state stage lang allowed/*
- `fabrewk.subject/4` `goal`: goal
- `fabrewk.subject/4` `event`: seq kind actor at
- `fabrewk.subject/4` `shown`: digest
- `fabrewk.subject/4` `accepting`: digest
- `fabrewk.subject/4` `halt`: code reason
- `fabrewk.subject/4` `next`: .

## `fabrewk config [<key>] [--json] [--compact]`

Muestra cada ajuste efectivo con su origen, los cambios no adoptados, las llaves, lo que tiene este equipo y cada control.

- `<key>`: Un solo ajuste, por su ruta de clave: muestra solo su valor y su origen.
- `--json`: Da la salida como un solo documento JSON con un campo schema.
- `--compact`: Da la salida en la forma compacta para agentes: el schema del documento, luego una línea por entrada, su etiqueta y sus campos separados por tabuladores, como los lista la referencia.
- `--help`: Muestra esta ayuda.

Movimientos que puede causar: ninguno.

Documentos con --json: `fabrewk.config/6`, `fabrewk.value/1`

Forma compacta (--compact), con la etiqueta y los campos de cada línea; un campo escrito como un punto es la entrada misma, y uno que pasa por * es una lista:

- `fabrewk.config/6` `config`: policy person backend tools/*
- `fabrewk.config/6` `value`: key source from value
- `fabrewk.config/6` `pending`: key effect place
- `fabrewk.config/6` `key`: alias kind touch
- `fabrewk.config/6` `machine`: space name present how version path
- `fabrewk.config/6` `extension`: name path digest
- `fabrewk.config/6` `control`: subject at guard control
- `fabrewk.config/6` `residual`: from risk
- `fabrewk.config/6` `detected`: name value how at why
- `fabrewk.config/6` `limit`: kind name value source detected declared
- `fabrewk.value/1` `value`: key source from value

Rechazos

- `POLICY_ABSENT`: No hay una política adoptada, así que no hay configuración efectiva ni mantenedores.
- `SETTINGS_INVALID`: Un archivo de ajustes no se lee o no valida.
- `SETTINGS_KEY_NOT_PERSONAL`: Un archivo personal tiene una clave que solo el archivo del proyecto puede fijar.
- `ALIAS_MISMATCH`: El archivo personal nombra a otro mantenedor que su directorio.
- `PRIVATE_FOLDER_PERMISSIONS`: La carpeta privada da acceso a alguien más que su dueño, así que Fabrewk no la lee.
- `KEY_UNKNOWN`: Ningún ajuste está declarado en esta ruta de clave.

## `fabrewk check [--json] [--compact]`

Verifica los ajustes, la política, el registro, el dominio, las credenciales y la carpeta privada.

- `--json`: Da la salida como un solo documento JSON con un campo schema.
- `--compact`: Da la salida en la forma compacta para agentes: el schema del documento, luego una línea por entrada, su etiqueta y sus campos separados por tabuladores, como los lista la referencia.
- `--help`: Muestra esta ayuda.

Movimientos que puede causar: ninguno.

Documentos con --json: `fabrewk.check/4`

Forma compacta (--compact), con la etiqueta y los campos de cada línea; un campo escrito como un punto es la entrada misma, y uno que pasa por * es una lista:

- `fabrewk.check/4` `check`: errors warnings
- `fabrewk.check/4` `finding`: check severity code path detail run
- `fabrewk.check/4` `skills`: tool listed names/* shadows/*
- `fabrewk.check/4` `detected`: name value how at why
- `fabrewk.check/4` `limit`: kind name value source detected declared

| | Verifica | Códigos | Control |
| --- | --- | --- | --- |
| C1 | Los archivos de ajustes se leen y validan, y el de cada mantenedor tiene solo claves personales. | `SETTINGS_INVALID`, `SETTINGS_KEY_NOT_PERSONAL`, `ALIAS_MISMATCH` | efectivo |
| C2 | Hay una política adoptada, y el archivo del proyecto es igual a ella o su cambio está pendiente. | `POLICY_ABSENT`, `POLICY_PENDING`, `INSTALLATION_INCOMPLETE` | efectivo |
| C3 | El registro se reproduce: versiones, resúmenes, forma canónica, cadenas, bifurcaciones, transiciones, firmas, identificadores. | `RECORD_VERSION_UNKNOWN`, `RECORD_BROKEN`, `RECORD_DIGEST_MISMATCH`, `RECORD_NONCANONICAL`, `RECORD_FORK`, `RECORD_TRANSITION_INVALID`, `ATTEMPT_ENDED`, `RECORD_SIGNATURE_INVALID`, `RECORD_ID_COLLISION` | efectivo |
| C4 | El registro existe y no ha retrocedido: efectivo donde se recorre la historia de Git, cooperativo en un solo equipo. | `RECORD_ABSENT`, `RECORD_ROLLBACK`, `MARK_INVALID` | efectivo |
| C5 | STATUS.md y RULES.md son lo que da una generación nueva a partir del registro. | `VIEW_STALE` | efectivo |
| C6 | Cada fermento tiene su encabezado Maestro y después su encabezado Agente, cada uno una sola vez fuera de bloques de código; o, hasta su primer barrido, las líneas o el separador que Fabrewk escribía antes de ellos. | `SEPARATOR_MISSING`, `SEPARATOR_AMBIGUOUS`, `SEPARATOR_DAMAGED` | efectivo |
| C7 | El alambique y la fórmula son los textos que un maestro aprobó por última vez, cada skill la versión que aprobó un maestro, y los archivos de las herramientas los que Fabrewk escribe con ellos. | `ALAMBIQUE_UNAPPROVED`, `FORMULA_UNAPPROVED`, `SKILL_CHANGED`, `TOOL_FILE_CHANGED` | efectivo |
| C8 | Las entradas del dominio, los alias, su archivo de ignorados y la regla de ignorados del producto. | `DOMAIN_UNKNOWN_ENTRY`, `ALIAS_INVALID`, `GITIGNORE_CHANGED`, `DOMAIN_NOT_IGNORED` | efectivo |
| C9 | Ningún archivo parece una credencial: una heurística. | `CREDENTIAL_SUSPECTED` | cooperativo |
| C10 | Los archivos del registro están confirmados donde el modo de publicación los confirma. | `RECORD_UNCOMMITTED` | efectivo |
| C11 | La carpeta privada da acceso solo a su dueño. | `PRIVATE_FOLDER_PERMISSIONS` | efectivo |
| C12 | Cada directorio de mantenedor está listado en la política, y su fermento, si tiene uno, es un archivo regular. | `MAINTAINER_UNLISTED`, `FERMENTO_MISSING` | efectivo |
| C13 | Después de la importación, bootstrap/ contiene exactamente los archivos importados, byte por byte, sin enlaces ni directorios vacíos. | `BOOTSTRAP_CHANGED` | efectivo |
| C14 | Lo que las extensiones globales necesitan en este equipo está, por su nombre: una variable de entorno definida, o un programa en PATH; ningún valor se lee ni se muestra. | `NEED_MISSING` | cooperativo |
| C15 | Cada subagente de la fase queda dentro de su marco: ningún campo que el adaptador no conozca, ninguna extensión ni modo fuera de él, sus herramientas, modelo y modo entre los que el marco permite. | `SUBAGENT_OUTSIDE` | efectivo |
| C16 | El archivo del equipo no tiene ninguna clave retirada, y es el que un maestro confirmó por última vez, como Fabrewk lo escribió. | `MACHINE_KEY_RETIRED`, `MACHINE_UNCONFIRMED` | cooperativo |

## `fabrewk assess [--mode <mode>] [--publication <mode>] [--alias <alias>] [--key <file>] [--tool <name>]… [--lang <tag>] [--purpose <text>] [--audience <text>] [--excluded <text>] [--json] [--compact]`

Evalúa este repositorio sin escribir nada: el dictamen con sus razones y el plan de lo que Fabrewk escribiría, con su digest.

- `--mode <mode>`: adopt, para que Fabrewk administre el repositorio, o review, para solo revisarlo; por omisión, adopt.
- `--publication <mode>`: Si los mantenedores publican .brewstillery/: published (con el producto), own-repository (un repositorio propio) o unpublished.
- `--alias <alias>`: El alias del primer maestro: minúsculas y dígitos, palabras unidas por un guion.
- `--key <file>`: El archivo con la única llave pública OpenSSH del primer maestro, la que usa Git para firmar.
- `--tool <name>`: Una herramienta integrada que declarar, por su nombre; una vez por cada una.
- `--lang <tag>`: El idioma canónico de la documentación del proyecto y el del primer maestro, como etiqueta de idioma; por omisión, en.
- `--purpose <text>`: La respuesta del primer alambique: qué debe lograr el proyecto, escrita tal cual.
- `--audience <text>`: La respuesta del primer alambique: para quién es el proyecto, escrita tal cual.
- `--excluded <text>`: La respuesta del primer alambique: qué deja fuera el proyecto, escrita tal cual.
- `--json`: Da la salida como un solo documento JSON con un campo schema.
- `--compact`: Da la salida en la forma compacta para agentes: el schema del documento, luego una línea por entrada, su etiqueta y sus campos separados por tabuladores, como los lista la referencia.
- `--help`: Muestra esta ayuda.

Movimientos que puede causar: ninguno.

Documentos con --json: `fabrewk.assessment/1`

Forma compacta (--compact), con la etiqueta y los campos de cada línea; un campo escrito como un punto es la entrada misma, y uno que pasa por * es una lista:

- `fabrewk.assessment/1` `assessment`: digest plan/verdict plan/incomplete/*
- `fabrewk.assessment/1` `reason`: reason blocks path detail
- `fabrewk.assessment/1` `effect`: kind file key count
- `fabrewk.assessment/1` `file`: path action
- `fabrewk.assessment/1` `warning`: title
- `fabrewk.assessment/1` `next`: shell command text
- `fabrewk.assessment/1` `apply`: shell command

Rechazos

- `NOT_A_REPOSITORY`: Esta no es la raíz del árbol de trabajo principal del repositorio.
- `ALIAS_INVALID`: Un nombre que no es un alias válido: minúsculas, dígitos y guiones sueltos, empezando con una letra, de 32 caracteres a lo más, y que no sea un nombre reservado.
- `PRIVATE_FOLDER_INCLUDED`: La configuración de Git nombra un archivo de la carpeta privada de Fabrewk, un include o su archivo de atributos, que Git abriría: assess se detiene antes de ejecutar cualquier otro Git.
- `TOOL_FAILED`: Una herramienta externa falló; lo que imprimió se guarda como evidencia y nunca se muestra aquí.
- `TOOL_MISSING`: Una herramienta que esto necesita no está en este equipo.

## `fabrewk apply <plan> [--mode <mode>] --publication <mode> --alias <alias> --key <file> [--tool <name>]… [--lang <tag>] [--purpose <text>] [--audience <text>] [--excluded <text>] --say <words> [--say-lang <tag>] [--json]`

Un maestro aplica el plan que imprimió assess, con las mismas opciones y sus propias palabras.

- `<plan>`: El digest del plan que imprimió assess.
- `--mode <mode>`: adopt, para que Fabrewk administre el repositorio, o review, para solo revisarlo; por omisión, adopt.
- `--publication <mode>`: Si los mantenedores publican .brewstillery/: published (con el producto), own-repository (un repositorio propio) o unpublished.
- `--alias <alias>`: El alias del primer maestro: minúsculas y dígitos, palabras unidas por un guion.
- `--key <file>`: El archivo con la única llave pública OpenSSH del primer maestro, la que usa Git para firmar.
- `--tool <name>`: Una herramienta integrada que declarar, por su nombre; una vez por cada una.
- `--lang <tag>`: El idioma canónico de la documentación del proyecto y el del primer maestro, como etiqueta de idioma; por omisión, en.
- `--purpose <text>`: La respuesta del primer alambique: qué debe lograr el proyecto, escrita tal cual.
- `--audience <text>`: La respuesta del primer alambique: para quién es el proyecto, escrita tal cual.
- `--excluded <text>`: La respuesta del primer alambique: qué deja fuera el proyecto, escrita tal cual.
- `--say <words>`: Tus propias palabras para esta decisión, guardadas tal cual y firmadas. Se rechazan las copiadas de un ejemplo, como «Estoy de acuerdo.». Si faltan en una terminal, se piden. Un agente las da solo para llevar el movimiento de una persona: las que esa persona dijo en el chat o en el fermento, tal cual; el agente SSH lo firma entonces, una vez que la persona confirma el uso de su llave.
- `--say-lang <tag>`: La etiqueta de idioma de tus palabras; por omisión, tu languages.agentInteraction.
- `--json`: Da la salida como un solo documento JSON con un campo schema.
- `--help`: Muestra esta ayuda.

Tus palabras: Dicen por qué traes Fabrewk a este repositorio como lo muestra el plan. El registro las guarda tal cual, firmadas con tu llave, con la instalación y la primera adopción de la política: tu primera decisión en el proyecto.

Movimientos que puede causar: `assessed` (repositorio evaluado), `publication-decided` (publicación decidida), `policy-adopted` (política adoptada), `alambique-baseline` (base del alambique), `installed` (instalado).

Documentos con --json: `fabrewk.applied/1`

Rechazos

- `AGENT_ENVIRONMENT`: Esto corre dentro de una extensión, que nunca lleva el movimiento de una persona, o dentro de un agente para una instalación, que la persona hace en su propia terminal; sus marcadores están en el entorno. El control es cooperativo: un proceso puede limpiar su entorno.
- `PLAN_CHANGED`: El plan que assess da ahora, con estas opciones, no es el nombrado, o cambió un archivo que el plan escribe: aplicarlo escribiría sobre lo que no viste.
- `VERDICT_NONE`: El veredicto del plan es none: lo bloquea una de las razones que da.
- `MODE_NOT_AVAILABLE`: El modo de revisión aún no está construido, así que un plan para él no se puede aplicar.
- `ROLE_FORBIDDEN`: La llave que firma este movimiento, o el mantenedor que nombra una propuesta desde el chat, no tiene en la política ningún rol que pueda hacerlo.
- `WORDS_MISSING`: Un movimiento de persona necesita tus propias palabras, dadas con --say: no vacías y en texto UTF-8 válido.
- `WORDS_COPIED`: Las palabras dadas son el ejemplo que imprime la ayuda, no las tuyas.
- `ALIAS_INVALID`: Un nombre que no es un alias válido: minúsculas, dígitos y guiones sueltos, empezando con una letra, de 32 caracteres a lo más, y que no sea un nombre reservado.
- `PRIVATE_FOLDER_INCLUDED`: La configuración de Git nombra un archivo de la carpeta privada de Fabrewk, un include o su archivo de atributos, que Git abriría: assess se detiene antes de ejecutar cualquier otro Git.
- `DOMAIN_NOT_IGNORED`: El repositorio del producto no ignora .brewstillery/, así que un commit ahí lo publicaría.
- `RECORD_ABSENT`: Aquí no hay registro.
- `INSTALLATION_INCOMPLETE`: Aquí empezó un apply que no terminó, así que ningún otro comando puede escribir hasta que termine.
- `POLICY_ABSENT`: No hay una política adoptada, así que no hay configuración efectiva ni mantenedores.
- `RECORD_BROKEN`: El registro está roto: sus archivos no forman una sola cadena sin cortes.
- `RECORD_DIGEST_MISMATCH`: El contenido de un archivo de evento no es el que su nombre registra.
- `RECORD_NONCANONICAL`: Un archivo de evento no está en forma canónica, así que no se puede confiar en su resumen.
- `RECORD_FORK`: Dos eventos ocupan el mismo lugar de un flujo: dos clones escribieron ahí.
- `RECORD_TRANSITION_INVALID`: Un evento está donde la tabla de transiciones no lo permite.
- `ATTEMPT_ENDED`: El registro termina un intento que no está abierto.
- `RECORD_SIGNATURE_INVALID`: El evento de una persona no está firmado con la llave y el rol que la política da a quien firma.
- `RECORD_VERSION_UNKNOWN`: Un evento no es de un esquema que esta versión de Fabrewk conozca.
- `RECORD_ID_COLLISION`: Dos etapas o dos tareas recibieron el mismo identificador.
- `RECORD_ROLLBACK`: El registro perdió eventos que tenía antes: un retroceso.
- `MARK_INVALID`: La marca del registro de este equipo (local/cache/heads.json) está dañada o nombra un evento que el registro no tiene en ese lugar.
- `CHECK_UNKNOWN`: Una verificación no pudo correr, así que su resultado es desconocido, y un resultado desconocido nunca es un pase.
- `NOT_A_REPOSITORY`: Esta no es la raíz del árbol de trabajo principal del repositorio.
- `HEAD_DETACHED`: El head de Git no nombra ninguna rama, así que no hay rama del registro.
- `PRIVATE_FOLDER_PERMISSIONS`: La carpeta privada da acceso a alguien más que su dueño, así que Fabrewk no la lee.
- `SETTINGS_INVALID`: Un archivo de ajustes no se lee o no valida.
- `LOCK_HELD`: Otro comando de Fabrewk tiene el candado del registro de este repositorio, u otra tarea está en ejecución: un escritor y una ejecución a la vez.
- `RECORD_HEAD_MOVED`: Algo escribió en el registro sin su candado mientras corría este comando; este comando no escribió nada.
- `RECORD_COMMIT_RACE`: La rama se movió mientras Fabrewk confirmaba el registro; sus eventos están escritos pero no confirmados.
- `TOOL_FAILED`: Una herramienta externa falló; lo que imprimió se guarda como evidencia y nunca se muestra aquí.
- `TOOL_MISSING`: Una herramienta que esto necesita no está en este equipo.

## `fabrewk onboard`

Hace en la terminal las preguntas de la instalación, muestra el plan y lo aplica con el sí explícito de la persona y sus propias palabras; dentro de un agente, imprime en cambio lo que el agente sigue para incorporar el repositorio.

- `--help`: Muestra esta ayuda.

Tus palabras: Las palabras que pide la entrevista después de tu sí dicen por qué traes Fabrewk a este repositorio como lo muestra el plan. El registro las guarda tal cual, firmadas con tu llave, con la instalación y la primera adopción de la política, como en apply.

Movimientos que puede causar: `assessed` (repositorio evaluado), `publication-decided` (publicación decidida), `policy-adopted` (política adoptada), `alambique-baseline` (base del alambique), `installed` (instalado).

Rechazos

- `TERMINAL_REQUIRED`: No hay una terminal donde hacer las preguntas, así que onboard no pregunta nada ni escribe nada.
- `NOT_A_REPOSITORY`: Esta no es la raíz del árbol de trabajo principal del repositorio.
- `ALIAS_INVALID`: Un nombre que no es un alias válido: minúsculas, dígitos y guiones sueltos, empezando con una letra, de 32 caracteres a lo más, y que no sea un nombre reservado.
- `PRIVATE_FOLDER_INCLUDED`: La configuración de Git nombra un archivo de la carpeta privada de Fabrewk, un include o su archivo de atributos, que Git abriría: assess se detiene antes de ejecutar cualquier otro Git.
- `PLAN_CHANGED`: El plan que assess da ahora, con estas opciones, no es el nombrado, o cambió un archivo que el plan escribe: aplicarlo escribiría sobre lo que no viste.
- `ROLE_FORBIDDEN`: La llave que firma este movimiento, o el mantenedor que nombra una propuesta desde el chat, no tiene en la política ningún rol que pueda hacerlo.
- `WORDS_COPIED`: Las palabras dadas son el ejemplo que imprime la ayuda, no las tuyas.
- `DOMAIN_NOT_IGNORED`: El repositorio del producto no ignora .brewstillery/, así que un commit ahí lo publicaría.
- `RECORD_ABSENT`: Aquí no hay registro.
- `INSTALLATION_INCOMPLETE`: Aquí empezó un apply que no terminó, así que ningún otro comando puede escribir hasta que termine.
- `POLICY_ABSENT`: No hay una política adoptada, así que no hay configuración efectiva ni mantenedores.
- `RECORD_BROKEN`: El registro está roto: sus archivos no forman una sola cadena sin cortes.
- `RECORD_DIGEST_MISMATCH`: El contenido de un archivo de evento no es el que su nombre registra.
- `RECORD_NONCANONICAL`: Un archivo de evento no está en forma canónica, así que no se puede confiar en su resumen.
- `RECORD_FORK`: Dos eventos ocupan el mismo lugar de un flujo: dos clones escribieron ahí.
- `RECORD_TRANSITION_INVALID`: Un evento está donde la tabla de transiciones no lo permite.
- `ATTEMPT_ENDED`: El registro termina un intento que no está abierto.
- `RECORD_SIGNATURE_INVALID`: El evento de una persona no está firmado con la llave y el rol que la política da a quien firma.
- `RECORD_VERSION_UNKNOWN`: Un evento no es de un esquema que esta versión de Fabrewk conozca.
- `RECORD_ID_COLLISION`: Dos etapas o dos tareas recibieron el mismo identificador.
- `RECORD_ROLLBACK`: El registro perdió eventos que tenía antes: un retroceso.
- `MARK_INVALID`: La marca del registro de este equipo (local/cache/heads.json) está dañada o nombra un evento que el registro no tiene en ese lugar.
- `CHECK_UNKNOWN`: Una verificación no pudo correr, así que su resultado es desconocido, y un resultado desconocido nunca es un pase.
- `HEAD_DETACHED`: El head de Git no nombra ninguna rama, así que no hay rama del registro.
- `PRIVATE_FOLDER_PERMISSIONS`: La carpeta privada da acceso a alguien más que su dueño, así que Fabrewk no la lee.
- `SETTINGS_INVALID`: Un archivo de ajustes no se lee o no valida.
- `LOCK_HELD`: Otro comando de Fabrewk tiene el candado del registro de este repositorio, u otra tarea está en ejecución: un escritor y una ejecución a la vez.
- `RECORD_HEAD_MOVED`: Algo escribió en el registro sin su candado mientras corría este comando; este comando no escribió nada.
- `RECORD_COMMIT_RACE`: La rama se movió mientras Fabrewk confirmaba el registro; sus eventos están escritos pero no confirmados.
- `TOOL_FAILED`: Una herramienta externa falló; lo que imprimió se guarda como evidencia y nunca se muestra aquí.
- `TOOL_MISSING`: Una herramienta que esto necesita no está en este equipo.

## `fabrewk adopt --say <words> [--say-lang <tag>] [--widen <key>]… [--json]`

Un maestro adopta el archivo del proyecto como la política vigente, nombrando cada ampliación que hace.

- `--say <words>`: Tus propias palabras para esta decisión, guardadas tal cual y firmadas. Se rechazan las copiadas de un ejemplo, como «Estoy de acuerdo.». Si faltan en una terminal, se piden. Un agente las da solo para llevar el movimiento de una persona: las que esa persona dijo en el chat o en el fermento, tal cual; el agente SSH lo firma entonces, una vez que la persona confirma el uso de su llave.
- `--say-lang <tag>`: La etiqueta de idioma de tus palabras; por omisión, tu languages.agentInteraction.
- `--widen <key>`: Nombra una ampliación de autoridad que hace este movimiento, por su ruta de clave; una vez por cada una.
- `--json`: Da la salida como un solo documento JSON con un campo schema.
- `--help`: Muestra esta ayuda.

Tus palabras: Dicen por qué adoptas el archivo del proyecto como la política vigente, y por qué cada ampliación que nombras. El registro las guarda tal cual, firmadas con tu llave, con la adopción; cada comando posterior lee la política que adoptaste.

Movimientos que puede causar: `policy-adopted` (política adoptada).

Documentos con --json: `fabrewk.adopted/2`

Rechazos

- `AGENT_ENVIRONMENT`: Esto corre dentro de una extensión, que nunca lleva el movimiento de una persona, o dentro de un agente para una instalación, que la persona hace en su propia terminal; sus marcadores están en el entorno. El control es cooperativo: un proceso puede limpiar su entorno.
- `ROLE_FORBIDDEN`: La llave que firma este movimiento, o el mantenedor que nombra una propuesta desde el chat, no tiene en la política ningún rol que pueda hacerlo.
- `WORDS_MISSING`: Un movimiento de persona necesita tus propias palabras, dadas con --say: no vacías y en texto UTF-8 válido.
- `WORDS_COPIED`: Las palabras dadas son el ejemplo que imprime la ayuda, no las tuyas.
- `SETTINGS_INVALID`: Un archivo de ajustes no se lee o no valida.
- `SETTINGS_KEY_NOT_PERSONAL`: Un archivo personal tiene una clave que solo el archivo del proyecto puede fijar.
- `ALIAS_MISMATCH`: El archivo personal nombra a otro mantenedor que su directorio.
- `ROLE_NOT_ENFORCED`: La política lista un supervisor, un rol que Fabrewk aún no hace cumplir.
- `POLICY_UNCOMMITTED`: El archivo del proyecto no está como se confirmó en el head de la rama del registro.
- `WIDENING_UNNAMED`: Un cambio amplía la autoridad sin nombrarse.
- `SIGNATURE_UNCONFIRMED`: El movimiento que lleva un agente lo firma solo el agente SSH, y no dio ninguna firma: no se alcanza ningún agente SSH (SSH_AUTH_SOCK), no tiene la llave con que firma Git, o no se confirmó el uso de la llave.
- `MOVE_NOT_ALLOWED`: La tabla de transiciones no permite este movimiento desde el estado del sujeto.
- `RECORD_ABSENT`: Aquí no hay registro.
- `INSTALLATION_INCOMPLETE`: Aquí empezó un apply que no terminó, así que ningún otro comando puede escribir hasta que termine.
- `POLICY_ABSENT`: No hay una política adoptada, así que no hay configuración efectiva ni mantenedores.
- `RECORD_BROKEN`: El registro está roto: sus archivos no forman una sola cadena sin cortes.
- `RECORD_DIGEST_MISMATCH`: El contenido de un archivo de evento no es el que su nombre registra.
- `RECORD_NONCANONICAL`: Un archivo de evento no está en forma canónica, así que no se puede confiar en su resumen.
- `RECORD_FORK`: Dos eventos ocupan el mismo lugar de un flujo: dos clones escribieron ahí.
- `RECORD_TRANSITION_INVALID`: Un evento está donde la tabla de transiciones no lo permite.
- `ATTEMPT_ENDED`: El registro termina un intento que no está abierto.
- `RECORD_SIGNATURE_INVALID`: El evento de una persona no está firmado con la llave y el rol que la política da a quien firma.
- `RECORD_VERSION_UNKNOWN`: Un evento no es de un esquema que esta versión de Fabrewk conozca.
- `RECORD_ID_COLLISION`: Dos etapas o dos tareas recibieron el mismo identificador.
- `RECORD_ROLLBACK`: El registro perdió eventos que tenía antes: un retroceso.
- `MARK_INVALID`: La marca del registro de este equipo (local/cache/heads.json) está dañada o nombra un evento que el registro no tiene en ese lugar.
- `CHECK_UNKNOWN`: Una verificación no pudo correr, así que su resultado es desconocido, y un resultado desconocido nunca es un pase.
- `DOMAIN_NOT_IGNORED`: El repositorio del producto no ignora .brewstillery/, así que un commit ahí lo publicaría.
- `NOT_A_REPOSITORY`: Esta no es la raíz del árbol de trabajo principal del repositorio.
- `HEAD_DETACHED`: El head de Git no nombra ninguna rama, así que no hay rama del registro.
- `PRIVATE_FOLDER_PERMISSIONS`: La carpeta privada da acceso a alguien más que su dueño, así que Fabrewk no la lee.
- `LOCK_HELD`: Otro comando de Fabrewk tiene el candado del registro de este repositorio, u otra tarea está en ejecución: un escritor y una ejecución a la vez.
- `RECORD_HEAD_MOVED`: Algo escribió en el registro sin su candado mientras corría este comando; este comando no escribió nada.
- `RECORD_COMMIT_RACE`: La rama se movió mientras Fabrewk confirmaba el registro; sus eventos están escritos pero no confirmados.
- `TOOL_FAILED`: Una herramienta externa falló; lo que imprimió se guarda como evidencia y nunca se muestra aquí.
- `TOOL_MISSING`: Una herramienta que esto necesita no está en este equipo.

## `fabrewk propose <file> [--json]`

Propone una etapa y sus tareas, o tareas para una etapa del registro, o una edición que un maestro pidió en el chat, desde un archivo JSON; no autoriza nada.

- `<file>`: El archivo JSON que describe la etapa y sus tareas, o la edición pedida en el chat; sus formatos van abajo.
- `--json`: Da la salida como un solo documento JSON con un campo schema.
- `--help`: Muestra esta ayuda.

Movimientos que puede causar: `stage-proposed` (etapa propuesta), `task-proposed` (tarea propuesta), `proposal-recorded` (propuesta registrada).

Documentos con --json: `fabrewk.proposed/2`, `fabrewk.asked/1`

El formato del archivo

```text
stage: un objeto con estos campos, o el identificador (s-…) de una etapa del registro
  lang: una etiqueta de idioma (BCP 47)
  goal: texto
  budget: un objeto con estos campos
    dispatches: un número entero, 1 o más
    minutes: un número entero, 1 o más
    tokens (opcional): un número entero, 1 o más
  checks: un objeto cuyos campos tienen cada uno un objeto con estos campos
    command: una lista, cada elemento texto
    network: true o false
    minutes: un número entero, 1 o más
    tools: una lista, cada elemento texto
  settings: un objeto cuyos campos tienen cada uno el valor de un ajuste
tasks: una lista de una tarea o más, cada una un objeto con estos campos
  name (opcional): un nombre para la tarea, que una tarea posterior del archivo puede dar entre sus dependencias
  lang: una etiqueta de idioma (BCP 47)
  goal: texto
  requirements: una lista, cada elemento un objeto con estos campos
    text: texto
    criterion: texto
  base: un commit (40 o 64 dígitos hexadecimales), o null
  dependencies: una lista, cada elemento el identificador de una tarea (t-…), o el nombre de una tarea anterior del archivo
  allowed: una lista, cada elemento texto
  profiles: un objeto con estos campos
    build: texto
    review: texto
  checks: una lista, cada elemento texto
  limits: un objeto con estos campos
    rounds: un número entero, 1 o más
    dispatches: un número entero, 1 o más
    minutes: un número entero, 1 o más
    tokens (opcional): un número entero, 1 o más
  delegationLanguage: una etiqueta de idioma (BCP 47)
  settings: un objeto cuyos campos tienen cada uno el valor de un ajuste

El archivo de una edición pedida en el chat, en cambio: un objeto con estos campos; asked lleva el alias del mantenedor que la pidió, sus palabras tal como las dijo, que el registro guarda con la propuesta, y la etiqueta de idioma de esas palabras; edit se redacta como en la respuesta de un barrido
  agent: un objeto con estos campos
    tool: texto
    provider: texto
    model: texto
  asked: un objeto con estos campos
    alias: texto
    text: texto
    lang: una etiqueta de idioma (BCP 47)
  edit: un objeto con estos campos
    target: texto
    base: dígitos hexadecimales
    units: una lista, cada elemento un objeto con estos campos
      kind: texto
      n (opcional): un número entero, 1 o más
      m (opcional): un número entero, 1 o más
      name (opcional): texto
      files (opcional): una lista, cada elemento un objeto con estos campos, o null
      assessment (opcional): un objeto con estos campos
        permissions: texto
        provenance: texto
        version: texto
        effects: texto
      table (opcional): texto
      text: texto, o null
    keys: una lista, cada elemento un objeto con estos campos
      point: texto
      key: texto
    result: dígitos hexadecimales
```

Rechazos

- `STAGE_CLOSED`: La etapa está cerrada, así que no se le puede agregar ninguna tarea.
- `TASK_INVALID`: Los campos de una etapa o de una tarea no son válidos.
- `PROTECTED_PATH`: Los archivos permitidos, o la copia del agente, alcanzan una ruta protegida (.git o .brewstillery).
- `PROTECTED_PATH_WILDCARD`: Un comodín entre los archivos permitidos coincide con una ruta o un nombre protegidos.
- `CHECK_DUPLICATE`: Una comprobación tiene dos definiciones distintas.
- `ANSWER_INVALID`: El archivo de la respuesta no tiene la forma que lee sweep, o uno de sus textos rompería las partes del fermento: un encabezado Maestro o Agente, una línea MAESTRO: o AGENTE:, o la marca del separador anterior.
- `MAINTAINER_UNLISTED`: Ese alias no es mantenedor de la política vigente.
- `ROLE_FORBIDDEN`: La llave que firma este movimiento, o el mantenedor que nombra una propuesta desde el chat, no tiene en la política ningún rol que pueda hacerlo.
- `RECORD_ABSENT`: Aquí no hay registro.
- `INSTALLATION_INCOMPLETE`: Aquí empezó un apply que no terminó, así que ningún otro comando puede escribir hasta que termine.
- `POLICY_ABSENT`: No hay una política adoptada, así que no hay configuración efectiva ni mantenedores.
- `RECORD_BROKEN`: El registro está roto: sus archivos no forman una sola cadena sin cortes.
- `RECORD_DIGEST_MISMATCH`: El contenido de un archivo de evento no es el que su nombre registra.
- `RECORD_NONCANONICAL`: Un archivo de evento no está en forma canónica, así que no se puede confiar en su resumen.
- `RECORD_FORK`: Dos eventos ocupan el mismo lugar de un flujo: dos clones escribieron ahí.
- `RECORD_TRANSITION_INVALID`: Un evento está donde la tabla de transiciones no lo permite.
- `ATTEMPT_ENDED`: El registro termina un intento que no está abierto.
- `RECORD_SIGNATURE_INVALID`: El evento de una persona no está firmado con la llave y el rol que la política da a quien firma.
- `RECORD_VERSION_UNKNOWN`: Un evento no es de un esquema que esta versión de Fabrewk conozca.
- `RECORD_ID_COLLISION`: Dos etapas o dos tareas recibieron el mismo identificador.
- `RECORD_ROLLBACK`: El registro perdió eventos que tenía antes: un retroceso.
- `MARK_INVALID`: La marca del registro de este equipo (local/cache/heads.json) está dañada o nombra un evento que el registro no tiene en ese lugar.
- `CHECK_UNKNOWN`: Una verificación no pudo correr, así que su resultado es desconocido, y un resultado desconocido nunca es un pase.
- `DOMAIN_NOT_IGNORED`: El repositorio del producto no ignora .brewstillery/, así que un commit ahí lo publicaría.
- `NOT_A_REPOSITORY`: Esta no es la raíz del árbol de trabajo principal del repositorio.
- `HEAD_DETACHED`: El head de Git no nombra ninguna rama, así que no hay rama del registro.
- `PRIVATE_FOLDER_PERMISSIONS`: La carpeta privada da acceso a alguien más que su dueño, así que Fabrewk no la lee.
- `SETTINGS_INVALID`: Un archivo de ajustes no se lee o no valida.
- `LOCK_HELD`: Otro comando de Fabrewk tiene el candado del registro de este repositorio, u otra tarea está en ejecución: un escritor y una ejecución a la vez.
- `RECORD_HEAD_MOVED`: Algo escribió en el registro sin su candado mientras corría este comando; este comando no escribió nada.
- `RECORD_COMMIT_RACE`: La rama se movió mientras Fabrewk confirmaba el registro; sus eventos están escritos pero no confirmados.
- `TOOL_FAILED`: Una herramienta externa falló; lo que imprimió se guarda como evidencia y nunca se muestra aquí.
- `TOOL_MISSING`: Una herramienta que esto necesita no está en este equipo.

## `fabrewk authorize <id> [--seen <digest>] --say <words> [--say-lang <tag>] [--widen <key>]… [--run] [--json]`

Un maestro, o un agente dentro de la fórmula aprobada, autoriza una tarea, o una etapa y sus tareas, tal como status las mostró; solo un maestro nombra una ampliación.

- `<id>`: La tarea o la etapa, por su identificador (t-… o s-…).
- `--seen <digest>`: El digest que status imprimió de lo que leíste; si el sujeto cambió desde entonces, el movimiento se niega. Si falta en una terminal, primero se muestra lo que el movimiento vincula.
- `--say <words>`: Tus propias palabras para esta decisión, guardadas tal cual y firmadas. Se rechazan las copiadas de un ejemplo, como «Estoy de acuerdo.». Si faltan en una terminal, se piden. Un agente las da solo para llevar el movimiento de una persona: las que esa persona dijo en el chat o en el fermento, tal cual; el agente SSH lo firma entonces, una vez que la persona confirma el uso de su llave.
- `--say-lang <tag>`: La etiqueta de idioma de tus palabras; por omisión, tu languages.agentInteraction.
- `--widen <key>`: Nombra una ampliación de autoridad que hace este movimiento, por su ruta de clave; una vez por cada una.
- `--run`: Inicia la ejecución en el mismo comando, después de la autorización.
- `--json`: Da la salida como un solo documento JSON con un campo schema.
- `--help`: Muestra esta ayuda.

Tus palabras: Dicen por qué autorizas la tarea o la etapa tal como status la mostró. El registro las guarda tal cual, firmadas con tu llave, con la autorización, y nombra cada ampliación que haces. Un agente dentro de la fórmula aprobada autoriza sin ellas.

Movimientos que puede causar: `task-authorized` (tarea autorizada), `stage-authorized` (etapa autorizada), `run-started` (ejecución iniciada), `attempt-started` (intento iniciado), `attempt-ended` (intento terminado), `candidate-recorded` (candidato registrado), `check-recorded` (comprobación registrada), `review-recorded` (revisión registrada), `task-verified` (tarea verificada), `task-halted` (tarea detenida).

Documentos con --json: `fabrewk.authorized/3`

Rechazos

- `AGENT_ENVIRONMENT`: Esto corre dentro de una extensión, que nunca lleva el movimiento de una persona, o dentro de un agente para una instalación, que la persona hace en su propia terminal; sus marcadores están en el entorno. El control es cooperativo: un proceso puede limpiar su entorno.
- `MOVE_NOT_ALLOWED`: La tabla de transiciones no permite este movimiento desde el estado del sujeto.
- `ROLE_FORBIDDEN`: La llave que firma este movimiento, o el mantenedor que nombra una propuesta desde el chat, no tiene en la política ningún rol que pueda hacerlo.
- `WORDS_MISSING`: Un movimiento de persona necesita tus propias palabras, dadas con --say: no vacías y en texto UTF-8 válido.
- `WORDS_COPIED`: Las palabras dadas son el ejemplo que imprime la ayuda, no las tuyas.
- `BOUND_EXCEEDED`: El movimiento sale de lo que la fórmula aprobada deja hacer a un agente: no hay un corte en curso, o el movimiento pasa un límite de la fase del corte, que el detalle nombra.
- `TASK_CHANGED`: La tarea, o el head de su flujo, cambió después de mostrarse.
- `CHECK_DUPLICATE`: Una comprobación tiene dos definiciones distintas.
- `PROTECTED_PATH`: Los archivos permitidos, o la copia del agente, alcanzan una ruta protegida (.git o .brewstillery).
- `PROTECTED_PATH_WILDCARD`: Un comodín entre los archivos permitidos coincide con una ruta o un nombre protegidos.
- `WIDENING_UNNAMED`: Un cambio amplía la autoridad sin nombrarse.
- `LIMIT_UNOBSERVABLE`: Hay un límite de tokens para una herramienta que no informa los tokens que usa, así que el límite no se podría cumplir.
- `DEPENDENCY_OPEN`: Una tarea de la que depende aún no está integrada.
- `BASE_MOVED`: El producto en la punta de la rama del registro no es el que dejaron la base de la tarea o la última integración de sus dependencias.
- `LOCK_HELD`: Otro comando de Fabrewk tiene el candado del registro de este repositorio, u otra tarea está en ejecución: un escritor y una ejecución a la vez.
- `ALAMBIQUE_UNAPPROVED`: El alambique no es el texto que un maestro aprobó por última vez: cambió a mano, o nunca se aprobó.
- `FORMULA_UNAPPROVED`: La fórmula no es el texto que un maestro aprobó por última vez: cambió, o nunca se aprobó.
- `SIGNATURE_UNCONFIRMED`: El movimiento que lleva un agente lo firma solo el agente SSH, y no dio ninguna firma: no se alcanza ningún agente SSH (SSH_AUTH_SOCK), no tiene la llave con que firma Git, o no se confirmó el uso de la llave.
- `RECORD_ABSENT`: Aquí no hay registro.
- `INSTALLATION_INCOMPLETE`: Aquí empezó un apply que no terminó, así que ningún otro comando puede escribir hasta que termine.
- `POLICY_ABSENT`: No hay una política adoptada, así que no hay configuración efectiva ni mantenedores.
- `RECORD_BROKEN`: El registro está roto: sus archivos no forman una sola cadena sin cortes.
- `RECORD_DIGEST_MISMATCH`: El contenido de un archivo de evento no es el que su nombre registra.
- `RECORD_NONCANONICAL`: Un archivo de evento no está en forma canónica, así que no se puede confiar en su resumen.
- `RECORD_FORK`: Dos eventos ocupan el mismo lugar de un flujo: dos clones escribieron ahí.
- `RECORD_TRANSITION_INVALID`: Un evento está donde la tabla de transiciones no lo permite.
- `ATTEMPT_ENDED`: El registro termina un intento que no está abierto.
- `RECORD_SIGNATURE_INVALID`: El evento de una persona no está firmado con la llave y el rol que la política da a quien firma.
- `RECORD_VERSION_UNKNOWN`: Un evento no es de un esquema que esta versión de Fabrewk conozca.
- `RECORD_ID_COLLISION`: Dos etapas o dos tareas recibieron el mismo identificador.
- `RECORD_ROLLBACK`: El registro perdió eventos que tenía antes: un retroceso.
- `MARK_INVALID`: La marca del registro de este equipo (local/cache/heads.json) está dañada o nombra un evento que el registro no tiene en ese lugar.
- `CHECK_UNKNOWN`: Una verificación no pudo correr, así que su resultado es desconocido, y un resultado desconocido nunca es un pase.
- `DOMAIN_NOT_IGNORED`: El repositorio del producto no ignora .brewstillery/, así que un commit ahí lo publicaría.
- `NOT_A_REPOSITORY`: Esta no es la raíz del árbol de trabajo principal del repositorio.
- `HEAD_DETACHED`: El head de Git no nombra ninguna rama, así que no hay rama del registro.
- `PRIVATE_FOLDER_PERMISSIONS`: La carpeta privada da acceso a alguien más que su dueño, así que Fabrewk no la lee.
- `SETTINGS_INVALID`: Un archivo de ajustes no se lee o no valida.
- `RECORD_HEAD_MOVED`: Algo escribió en el registro sin su candado mientras corría este comando; este comando no escribió nada.
- `RECORD_COMMIT_RACE`: La rama se movió mientras Fabrewk confirmaba el registro; sus eventos están escritos pero no confirmados.
- `TOOL_FAILED`: Una herramienta externa falló; lo que imprimió se guarda como evidencia y nunca se muestra aquí.
- `TOOL_MISSING`: Una herramienta que esto necesita no está en este equipo.

## `fabrewk accept <task> [--seen <digest>] --say <words> [--say-lang <tag>] [--json]`

Un maestro, o un agente dentro de la fórmula aprobada una vez verificada la tarea, acepta el candidato de una tarea tal como lo mostró status, y Fabrewk lo integra en la rama del registro.

- `<task>`: La tarea, por su identificador (t-…).
- `--seen <digest>`: El digest que status imprimió de lo que leíste; si el sujeto cambió desde entonces, el movimiento se niega. Si falta en una terminal, primero se muestra lo que el movimiento vincula.
- `--say <words>`: Tus propias palabras para esta decisión, guardadas tal cual y firmadas. Se rechazan las copiadas de un ejemplo, como «Estoy de acuerdo.». Si faltan en una terminal, se piden. Un agente las da solo para llevar el movimiento de una persona: las que esa persona dijo en el chat o en el fermento, tal cual; el agente SSH lo firma entonces, una vez que la persona confirma el uso de su llave.
- `--say-lang <tag>`: La etiqueta de idioma de tus palabras; por omisión, tu languages.agentInteraction.
- `--json`: Da la salida como un solo documento JSON con un campo schema.
- `--help`: Muestra esta ayuda.

Tus palabras: Dicen por qué aceptas el candidato de la tarea tal como status lo mostró. El registro las guarda tal cual, firmadas con tu llave, con la aceptación, y Fabrewk integra el candidato. Un agente dentro de la fórmula aprobada acepta sin ellas una tarea verificada.

Movimientos que puede causar: `task-accepted` (tarea aceptada), `merge-failed` (integración fallida), `task-integrated` (tarea integrada).

Documentos con --json: `fabrewk.accepted/1`

Rechazos

- `AGENT_ENVIRONMENT`: Esto corre dentro de una extensión, que nunca lleva el movimiento de una persona, o dentro de un agente para una instalación, que la persona hace en su propia terminal; sus marcadores están en el entorno. El control es cooperativo: un proceso puede limpiar su entorno.
- `MOVE_NOT_ALLOWED`: La tabla de transiciones no permite este movimiento desde el estado del sujeto.
- `ROLE_FORBIDDEN`: La llave que firma este movimiento, o el mantenedor que nombra una propuesta desde el chat, no tiene en la política ningún rol que pueda hacerlo.
- `WORDS_MISSING`: Un movimiento de persona necesita tus propias palabras, dadas con --say: no vacías y en texto UTF-8 válido.
- `WORDS_COPIED`: Las palabras dadas son el ejemplo que imprime la ayuda, no las tuyas.
- `BOUND_EXCEEDED`: El movimiento sale de lo que la fórmula aprobada deja hacer a un agente: no hay un corte en curso, o el movimiento pasa un límite de la fase del corte, que el detalle nombra.
- `TASK_CHANGED`: La tarea, o el head de su flujo, cambió después de mostrarse.
- `EVIDENCE_STALE`: La identidad de un check ya no coincide: cambió el árbol de producto del candidato, la definición del check, la política, la versión de una herramienta nombrada o la plataforma.
- `ALAMBIQUE_UNAPPROVED`: El alambique no es el texto que un maestro aprobó por última vez: cambió a mano, o nunca se aprobó.
- `FORMULA_UNAPPROVED`: La fórmula no es el texto que un maestro aprobó por última vez: cambió, o nunca se aprobó.
- `PROTECTED_PATH`: Los archivos permitidos, o la copia del agente, alcanzan una ruta protegida (.git o .brewstillery).
- `PROTECTED_PATH_WILDCARD`: Un comodín entre los archivos permitidos coincide con una ruta o un nombre protegidos.
- `LANE_VIOLATION`: La copia del agente cambia un archivo fuera de los archivos permitidos de la tarea, una ruta que no es texto válido, o deja una entrada que no es un archivo, un enlace ni un directorio.
- `BASE_MOVED`: El producto en la punta de la rama del registro no es el que dejaron la base de la tarea o la última integración de sus dependencias.
- `WORKTREE_DIRTY`: Un archivo que la integración escribiría no tiene, en el árbol de trabajo ni en el índice, ni el contenido de la base ni el del candidato: una edición de la persona, que nunca se sobrescribe.
- `SIGNATURE_UNCONFIRMED`: El movimiento que lleva un agente lo firma solo el agente SSH, y no dio ninguna firma: no se alcanza ningún agente SSH (SSH_AUTH_SOCK), no tiene la llave con que firma Git, o no se confirmó el uso de la llave.
- `RECORD_ABSENT`: Aquí no hay registro.
- `INSTALLATION_INCOMPLETE`: Aquí empezó un apply que no terminó, así que ningún otro comando puede escribir hasta que termine.
- `POLICY_ABSENT`: No hay una política adoptada, así que no hay configuración efectiva ni mantenedores.
- `RECORD_BROKEN`: El registro está roto: sus archivos no forman una sola cadena sin cortes.
- `RECORD_DIGEST_MISMATCH`: El contenido de un archivo de evento no es el que su nombre registra.
- `RECORD_NONCANONICAL`: Un archivo de evento no está en forma canónica, así que no se puede confiar en su resumen.
- `RECORD_FORK`: Dos eventos ocupan el mismo lugar de un flujo: dos clones escribieron ahí.
- `RECORD_TRANSITION_INVALID`: Un evento está donde la tabla de transiciones no lo permite.
- `ATTEMPT_ENDED`: El registro termina un intento que no está abierto.
- `RECORD_SIGNATURE_INVALID`: El evento de una persona no está firmado con la llave y el rol que la política da a quien firma.
- `RECORD_VERSION_UNKNOWN`: Un evento no es de un esquema que esta versión de Fabrewk conozca.
- `RECORD_ID_COLLISION`: Dos etapas o dos tareas recibieron el mismo identificador.
- `RECORD_ROLLBACK`: El registro perdió eventos que tenía antes: un retroceso.
- `MARK_INVALID`: La marca del registro de este equipo (local/cache/heads.json) está dañada o nombra un evento que el registro no tiene en ese lugar.
- `CHECK_UNKNOWN`: Una verificación no pudo correr, así que su resultado es desconocido, y un resultado desconocido nunca es un pase.
- `DOMAIN_NOT_IGNORED`: El repositorio del producto no ignora .brewstillery/, así que un commit ahí lo publicaría.
- `NOT_A_REPOSITORY`: Esta no es la raíz del árbol de trabajo principal del repositorio.
- `HEAD_DETACHED`: El head de Git no nombra ninguna rama, así que no hay rama del registro.
- `PRIVATE_FOLDER_PERMISSIONS`: La carpeta privada da acceso a alguien más que su dueño, así que Fabrewk no la lee.
- `SETTINGS_INVALID`: Un archivo de ajustes no se lee o no valida.
- `LOCK_HELD`: Otro comando de Fabrewk tiene el candado del registro de este repositorio, u otra tarea está en ejecución: un escritor y una ejecución a la vez.
- `RECORD_HEAD_MOVED`: Algo escribió en el registro sin su candado mientras corría este comando; este comando no escribió nada.
- `RECORD_COMMIT_RACE`: La rama se movió mientras Fabrewk confirmaba el registro; sus eventos están escritos pero no confirmados.
- `TOOL_FAILED`: Una herramienta externa falló; lo que imprimió se guarda como evidencia y nunca se muestra aquí.
- `TOOL_MISSING`: Una herramienta que esto necesita no está en este equipo.

## `fabrewk reject <task> --say <words> [--say-lang <tag>] [--json]`

Un maestro rechaza una tarea y dice por qué, o un agente dentro de la fórmula aprobada la rechaza.

- `<task>`: La tarea, por su identificador (t-…).
- `--say <words>`: Tus propias palabras para esta decisión, guardadas tal cual y firmadas. Se rechazan las copiadas de un ejemplo, como «Estoy de acuerdo.». Si faltan en una terminal, se piden. Un agente las da solo para llevar el movimiento de una persona: las que esa persona dijo en el chat o en el fermento, tal cual; el agente SSH lo firma entonces, una vez que la persona confirma el uso de su llave.
- `--say-lang <tag>`: La etiqueta de idioma de tus palabras; por omisión, tu languages.agentInteraction.
- `--json`: Da la salida como un solo documento JSON con un campo schema.
- `--help`: Muestra esta ayuda.

Tus palabras: Dicen por qué rechazas la tarea: qué está mal, para que quien la corrija lo sepa. El registro las guarda tal cual, firmadas con tu llave, con el rechazo.

Movimientos que puede causar: `task-rejected` (tarea rechazada).

Documentos con --json: `fabrewk.rejected/2`

Rechazos

- `AGENT_ENVIRONMENT`: Esto corre dentro de una extensión, que nunca lleva el movimiento de una persona, o dentro de un agente para una instalación, que la persona hace en su propia terminal; sus marcadores están en el entorno. El control es cooperativo: un proceso puede limpiar su entorno.
- `MOVE_NOT_ALLOWED`: La tabla de transiciones no permite este movimiento desde el estado del sujeto.
- `ROLE_FORBIDDEN`: La llave que firma este movimiento, o el mantenedor que nombra una propuesta desde el chat, no tiene en la política ningún rol que pueda hacerlo.
- `WORDS_MISSING`: Un movimiento de persona necesita tus propias palabras, dadas con --say: no vacías y en texto UTF-8 válido.
- `WORDS_COPIED`: Las palabras dadas son el ejemplo que imprime la ayuda, no las tuyas.
- `BOUND_EXCEEDED`: El movimiento sale de lo que la fórmula aprobada deja hacer a un agente: no hay un corte en curso, o el movimiento pasa un límite de la fase del corte, que el detalle nombra.
- `MERGE_IN_PROGRESS`: El candidato actual de la tarea está aceptado, y su integración puede estar a medias.
- `SIGNATURE_UNCONFIRMED`: El movimiento que lleva un agente lo firma solo el agente SSH, y no dio ninguna firma: no se alcanza ningún agente SSH (SSH_AUTH_SOCK), no tiene la llave con que firma Git, o no se confirmó el uso de la llave.
- `RECORD_ABSENT`: Aquí no hay registro.
- `INSTALLATION_INCOMPLETE`: Aquí empezó un apply que no terminó, así que ningún otro comando puede escribir hasta que termine.
- `POLICY_ABSENT`: No hay una política adoptada, así que no hay configuración efectiva ni mantenedores.
- `RECORD_BROKEN`: El registro está roto: sus archivos no forman una sola cadena sin cortes.
- `RECORD_DIGEST_MISMATCH`: El contenido de un archivo de evento no es el que su nombre registra.
- `RECORD_NONCANONICAL`: Un archivo de evento no está en forma canónica, así que no se puede confiar en su resumen.
- `RECORD_FORK`: Dos eventos ocupan el mismo lugar de un flujo: dos clones escribieron ahí.
- `RECORD_TRANSITION_INVALID`: Un evento está donde la tabla de transiciones no lo permite.
- `ATTEMPT_ENDED`: El registro termina un intento que no está abierto.
- `RECORD_SIGNATURE_INVALID`: El evento de una persona no está firmado con la llave y el rol que la política da a quien firma.
- `RECORD_VERSION_UNKNOWN`: Un evento no es de un esquema que esta versión de Fabrewk conozca.
- `RECORD_ID_COLLISION`: Dos etapas o dos tareas recibieron el mismo identificador.
- `RECORD_ROLLBACK`: El registro perdió eventos que tenía antes: un retroceso.
- `MARK_INVALID`: La marca del registro de este equipo (local/cache/heads.json) está dañada o nombra un evento que el registro no tiene en ese lugar.
- `CHECK_UNKNOWN`: Una verificación no pudo correr, así que su resultado es desconocido, y un resultado desconocido nunca es un pase.
- `DOMAIN_NOT_IGNORED`: El repositorio del producto no ignora .brewstillery/, así que un commit ahí lo publicaría.
- `NOT_A_REPOSITORY`: Esta no es la raíz del árbol de trabajo principal del repositorio.
- `HEAD_DETACHED`: El head de Git no nombra ninguna rama, así que no hay rama del registro.
- `PRIVATE_FOLDER_PERMISSIONS`: La carpeta privada da acceso a alguien más que su dueño, así que Fabrewk no la lee.
- `SETTINGS_INVALID`: Un archivo de ajustes no se lee o no valida.
- `LOCK_HELD`: Otro comando de Fabrewk tiene el candado del registro de este repositorio, u otra tarea está en ejecución: un escritor y una ejecución a la vez.
- `RECORD_HEAD_MOVED`: Algo escribió en el registro sin su candado mientras corría este comando; este comando no escribió nada.
- `RECORD_COMMIT_RACE`: La rama se movió mientras Fabrewk confirmaba el registro; sus eventos están escritos pero no confirmados.
- `TOOL_FAILED`: Una herramienta externa falló; lo que imprimió se guarda como evidencia y nunca se muestra aquí.
- `TOOL_MISSING`: Una herramienta que esto necesita no está en este equipo.

## `fabrewk run <id> --say <words> [--say-lang <tag>] [--json]`

Un maestro, o un agente dentro de la fórmula aprobada, inicia la ejecución confinada de una tarea autorizada, o de la siguiente de una etapa, o termina la integración de una tarea aceptada.

- `<id>`: La tarea o la etapa, por su identificador (t-… o s-…).
- `--say <words>`: Tus propias palabras para esta decisión, guardadas tal cual y firmadas. Se rechazan las copiadas de un ejemplo, como «Estoy de acuerdo.». Si faltan en una terminal, se piden. Un agente las da solo para llevar el movimiento de una persona: las que esa persona dijo en el chat o en el fermento, tal cual; el agente SSH lo firma entonces, una vez que la persona confirma el uso de su llave.
- `--say-lang <tag>`: La etiqueta de idioma de tus palabras; por omisión, tu languages.agentInteraction.
- `--json`: Da la salida como un solo documento JSON con un campo schema.
- `--help`: Muestra esta ayuda.

Tus palabras: Dicen por qué inicias la ejecución de una tarea autorizada: el registro las guarda tal cual, firmadas con tu llave. Terminar la integración de una tarea aceptada también las pide, y el registro guarda solo los eventos de Fabrewk de esa integración (D-087 punto 2). Un agente dentro de la fórmula aprobada ejecuta sin ellas.

Movimientos que puede causar: `run-started` (ejecución iniciada), `attempt-started` (intento iniciado), `attempt-ended` (intento terminado), `candidate-recorded` (candidato registrado), `check-recorded` (comprobación registrada), `review-recorded` (revisión registrada), `task-verified` (tarea verificada), `task-halted` (tarea detenida), `merge-failed` (integración fallida), `task-integrated` (tarea integrada).

Documentos con --json: `fabrewk.run/2`, `fabrewk.accepted/1`

Rechazos

- `AGENT_ENVIRONMENT`: Esto corre dentro de una extensión, que nunca lleva el movimiento de una persona, o dentro de un agente para una instalación, que la persona hace en su propia terminal; sus marcadores están en el entorno. El control es cooperativo: un proceso puede limpiar su entorno.
- `MOVE_NOT_ALLOWED`: La tabla de transiciones no permite este movimiento desde el estado del sujeto.
- `ROLE_FORBIDDEN`: La llave que firma este movimiento, o el mantenedor que nombra una propuesta desde el chat, no tiene en la política ningún rol que pueda hacerlo.
- `WORDS_MISSING`: Un movimiento de persona necesita tus propias palabras, dadas con --say: no vacías y en texto UTF-8 válido.
- `WORDS_COPIED`: Las palabras dadas son el ejemplo que imprime la ayuda, no las tuyas.
- `BOUND_EXCEEDED`: El movimiento sale de lo que la fórmula aprobada deja hacer a un agente: no hay un corte en curso, o el movimiento pasa un límite de la fase del corte, que el detalle nombra.
- `DEPENDENCY_OPEN`: Una tarea de la que depende aún no está integrada.
- `BASE_MOVED`: El producto en la punta de la rama del registro no es el que dejaron la base de la tarea o la última integración de sus dependencias.
- `LOCK_HELD`: Otro comando de Fabrewk tiene el candado del registro de este repositorio, u otra tarea está en ejecución: un escritor y una ejecución a la vez.
- `WIDENING_UNNAMED`: Un cambio amplía la autoridad sin nombrarse.
- `ALAMBIQUE_UNAPPROVED`: El alambique no es el texto que un maestro aprobó por última vez: cambió a mano, o nunca se aprobó.
- `FORMULA_UNAPPROVED`: La fórmula no es el texto que un maestro aprobó por última vez: cambió, o nunca se aprobó.
- `ROUNDS_EXHAUSTED`: Las rondas de revisión de la tarea desde su autorización están gastadas; no se empieza ninguna ronda más.
- `BUDGET_EXHAUSTED`: Los despachos, minutos o tokens de la tarea o de su etapa están gastados, o no se puede saber lo gastado; no se despacha nada más.
- `PROVIDER_MISSING`: review.differentProvider es require, y el proveedor del perfil de revisión es el del constructor, o su herramienta no está.
- `CHECK_DUPLICATE`: Una comprobación tiene dos definiciones distintas.
- `SIGNATURE_UNCONFIRMED`: El movimiento que lleva un agente lo firma solo el agente SSH, y no dio ninguna firma: no se alcanza ningún agente SSH (SSH_AUTH_SOCK), no tiene la llave con que firma Git, o no se confirmó el uso de la llave.
- `RECORD_ABSENT`: Aquí no hay registro.
- `INSTALLATION_INCOMPLETE`: Aquí empezó un apply que no terminó, así que ningún otro comando puede escribir hasta que termine.
- `POLICY_ABSENT`: No hay una política adoptada, así que no hay configuración efectiva ni mantenedores.
- `RECORD_BROKEN`: El registro está roto: sus archivos no forman una sola cadena sin cortes.
- `RECORD_DIGEST_MISMATCH`: El contenido de un archivo de evento no es el que su nombre registra.
- `RECORD_NONCANONICAL`: Un archivo de evento no está en forma canónica, así que no se puede confiar en su resumen.
- `RECORD_FORK`: Dos eventos ocupan el mismo lugar de un flujo: dos clones escribieron ahí.
- `RECORD_TRANSITION_INVALID`: Un evento está donde la tabla de transiciones no lo permite.
- `ATTEMPT_ENDED`: El registro termina un intento que no está abierto.
- `RECORD_SIGNATURE_INVALID`: El evento de una persona no está firmado con la llave y el rol que la política da a quien firma.
- `RECORD_VERSION_UNKNOWN`: Un evento no es de un esquema que esta versión de Fabrewk conozca.
- `RECORD_ID_COLLISION`: Dos etapas o dos tareas recibieron el mismo identificador.
- `RECORD_ROLLBACK`: El registro perdió eventos que tenía antes: un retroceso.
- `MARK_INVALID`: La marca del registro de este equipo (local/cache/heads.json) está dañada o nombra un evento que el registro no tiene en ese lugar.
- `CHECK_UNKNOWN`: Una verificación no pudo correr, así que su resultado es desconocido, y un resultado desconocido nunca es un pase.
- `DOMAIN_NOT_IGNORED`: El repositorio del producto no ignora .brewstillery/, así que un commit ahí lo publicaría.
- `NOT_A_REPOSITORY`: Esta no es la raíz del árbol de trabajo principal del repositorio.
- `HEAD_DETACHED`: El head de Git no nombra ninguna rama, así que no hay rama del registro.
- `PRIVATE_FOLDER_PERMISSIONS`: La carpeta privada da acceso a alguien más que su dueño, así que Fabrewk no la lee.
- `SETTINGS_INVALID`: Un archivo de ajustes no se lee o no valida.
- `RECORD_HEAD_MOVED`: Algo escribió en el registro sin su candado mientras corría este comando; este comando no escribió nada.
- `RECORD_COMMIT_RACE`: La rama se movió mientras Fabrewk confirmaba el registro; sus eventos están escritos pero no confirmados.
- `TOOL_FAILED`: Una herramienta externa falló; lo que imprimió se guarda como evidencia y nunca se muestra aquí.
- `TOOL_MISSING`: Una herramienta que esto necesita no está en este equipo.

## `fabrewk sweep <alias> --answer <file> [--json]`

Registra la respuesta del integrador al fermento de un mantenedor: lo que recomienda y las ediciones que redacta, y escribe la respuesta debajo del encabezado Agente del fermento, que nunca entra en un commit, y convierte una sola vez un fermento de una forma anterior.

- `<alias>`: El mantenedor, por su alias.
- `--answer <file>`: El archivo JSON con la respuesta del integrador; su formato va abajo.
- `--json`: Da la salida como un solo documento JSON con un campo schema.
- `--help`: Muestra esta ayuda.

Movimientos que puede causar: `sweep-recorded` (barrido registrado), `proposal-recorded` (propuesta registrada), `proposal-withdrawn` (propuesta retirada).

Documentos con --json: `fabrewk.swept/3`

El formato del archivo

```text
El archivo de la respuesta: un objeto con estos campos
  agent: un objeto con estos campos
    tool: texto
    provider: texto
    model: texto
  ideas: una lista, cada elemento un objeto con estos campos
    idea: texto
    recommendation: un objeto con estos campos
      point: texto
      clarify: texto
      destination: texto
    edit (opcional): un objeto con estos campos
      target: texto
      base: dígitos hexadecimales
      units: una lista, cada elemento un objeto con estos campos
        kind: texto
        n (opcional): un número entero, 1 o más
        m (opcional): un número entero, 1 o más
        name (opcional): texto
        files (opcional): una lista, cada elemento un objeto con estos campos, o null
        assessment (opcional): un objeto con estos campos
          permissions: texto
          provenance: texto
          version: texto
          effects: texto
        table (opcional): texto
        text: texto, o null
      keys: una lista, cada elemento un objeto con estos campos
        point: texto
        key: texto
      result: dígitos hexadecimales
  withdraw (opcional): una lista, cada elemento el identificador de una propuesta (p-…)

Cada idea es un pasaje del texto del mantenedor, tal como está y una sola vez en su entrada, numerada o no; las ideas van en el orden en que el integrador las responde, y el registro guarda solo el digest de cada una. withdraw retira propuestas pendientes de ese fermento. La unidad de una edición es la apertura (kind opening), una sección (kind section, n), un punto (kind point, n y m), una regla (kind rule, n; un texto null la quita) o el texto completo de la fórmula (kind formula); target es alambique, rules, formula o extensions, una edición de rules lleva solo unidades de regla y una de la fórmula su única unidad formula. Una edición de extensions lleva una sola unidad, con su nombre (name) y su evaluación (assessment: permissions, provenance, version, effects): una skill (kind skill, text null, files cada uno con su path y su text, SKILL.md entre ellos; files null la quita), cuyos base y result son los digests de sus archivos antes y después, o una declaración (kind declaration, table globals, models, profiles o checks, globals si falta; text la tabla [<table>.<name>] sola; null la quita), cuyo base es la política vigente y result el archivo del proyecto que da.```

Rechazos

- `ALIAS_INVALID`: Un nombre que no es un alias válido: minúsculas, dígitos y guiones sueltos, empezando con una letra, de 32 caracteres a lo más, y que no sea un nombre reservado.
- `MAINTAINER_UNLISTED`: Ese alias no es mantenedor de la política vigente.
- `FERMENTO_MISSING`: El fermento.md del mantenedor no es un archivo regular, o se llega a él por un enlace.
- `SEPARATOR_MISSING`: El fermento no tiene encabezado Maestro o no tiene encabezado Agente, solo en su línea fuera de los bloques de código.
- `SEPARATOR_AMBIGUOUS`: El encabezado Maestro o el encabezado Agente está más de una vez fuera de los bloques de código, o el separador anterior está más de una vez.
- `SEPARATOR_DAMAGED`: El encabezado Agente está arriba del encabezado Maestro, o las líneas alrededor de la marca del separador anterior no son una versión que Fabrewk escribe, o el archivo no es texto válido.
- `ANSWER_INVALID`: El archivo de la respuesta no tiene la forma que lee sweep, o uno de sus textos rompería las partes del fermento: un encabezado Maestro o Agente, una línea MAESTRO: o AGENTE:, o la marca del separador anterior.
- `POINT_CHANGED`: Una idea de la respuesta no está, tal como se da, una sola vez en la entrada del fermento.
- `PROPOSAL_UNKNOWN`: Ninguna propuesta del registro tiene ese identificador.
- `MOVE_NOT_ALLOWED`: La tabla de transiciones no permite este movimiento desde el estado del sujeto.
- `INPUT_CHANGED`: La entrada del fermento cambió mientras corría el barrido.
- `RECORD_ABSENT`: Aquí no hay registro.
- `INSTALLATION_INCOMPLETE`: Aquí empezó un apply que no terminó, así que ningún otro comando puede escribir hasta que termine.
- `POLICY_ABSENT`: No hay una política adoptada, así que no hay configuración efectiva ni mantenedores.
- `RECORD_BROKEN`: El registro está roto: sus archivos no forman una sola cadena sin cortes.
- `RECORD_DIGEST_MISMATCH`: El contenido de un archivo de evento no es el que su nombre registra.
- `RECORD_NONCANONICAL`: Un archivo de evento no está en forma canónica, así que no se puede confiar en su resumen.
- `RECORD_FORK`: Dos eventos ocupan el mismo lugar de un flujo: dos clones escribieron ahí.
- `RECORD_TRANSITION_INVALID`: Un evento está donde la tabla de transiciones no lo permite.
- `ATTEMPT_ENDED`: El registro termina un intento que no está abierto.
- `RECORD_SIGNATURE_INVALID`: El evento de una persona no está firmado con la llave y el rol que la política da a quien firma.
- `RECORD_VERSION_UNKNOWN`: Un evento no es de un esquema que esta versión de Fabrewk conozca.
- `RECORD_ID_COLLISION`: Dos etapas o dos tareas recibieron el mismo identificador.
- `RECORD_ROLLBACK`: El registro perdió eventos que tenía antes: un retroceso.
- `MARK_INVALID`: La marca del registro de este equipo (local/cache/heads.json) está dañada o nombra un evento que el registro no tiene en ese lugar.
- `CHECK_UNKNOWN`: Una verificación no pudo correr, así que su resultado es desconocido, y un resultado desconocido nunca es un pase.
- `DOMAIN_NOT_IGNORED`: El repositorio del producto no ignora .brewstillery/, así que un commit ahí lo publicaría.
- `NOT_A_REPOSITORY`: Esta no es la raíz del árbol de trabajo principal del repositorio.
- `HEAD_DETACHED`: El head de Git no nombra ninguna rama, así que no hay rama del registro.
- `PRIVATE_FOLDER_PERMISSIONS`: La carpeta privada da acceso a alguien más que su dueño, así que Fabrewk no la lee.
- `SETTINGS_INVALID`: Un archivo de ajustes no se lee o no valida.
- `LOCK_HELD`: Otro comando de Fabrewk tiene el candado del registro de este repositorio, u otra tarea está en ejecución: un escritor y una ejecución a la vez.
- `RECORD_HEAD_MOVED`: Algo escribió en el registro sin su candado mientras corría este comando; este comando no escribió nada.
- `RECORD_COMMIT_RACE`: La rama se movió mientras Fabrewk confirmaba el registro; sus eventos están escritos pero no confirmados.
- `TOOL_FAILED`: Una herramienta externa falló; lo que imprimió se guarda como evidencia y nunca se muestra aquí.
- `TOOL_MISSING`: Una herramienta que esto necesita no está en este equipo.

## `fabrewk import <commit> [--json]`

Registra como primera aprobación de la fórmula el commit firmado de un maestro que cambia solo FORMULA.md, una vez que Git lo verifica contra la llave de un maestro de la política vigente; no pide palabras ni hace una firma nueva.

- `<commit>`: El commit, como Git lo nombra.
- `--json`: Da la salida como un solo documento JSON con un campo schema.
- `--help`: Muestra esta ayuda.

Movimientos que puede causar: `formula-imported` (aprobación de la fórmula importada).

Documentos con --json: `fabrewk.imported/1`

Rechazos

- `MOVE_NOT_ALLOWED`: La tabla de transiciones no permite este movimiento desde el estado del sujeto.
- `FORMULA_BRIDGE_INVALID`: El commit no es el puente de la fórmula: no está en la historia de la rama del registro, cambia más que FORMULA.md o no la cambia, o Git no verifica su firma contra la llave de un maestro de la política vigente.
- `RECORD_ABSENT`: Aquí no hay registro.
- `INSTALLATION_INCOMPLETE`: Aquí empezó un apply que no terminó, así que ningún otro comando puede escribir hasta que termine.
- `POLICY_ABSENT`: No hay una política adoptada, así que no hay configuración efectiva ni mantenedores.
- `RECORD_BROKEN`: El registro está roto: sus archivos no forman una sola cadena sin cortes.
- `RECORD_DIGEST_MISMATCH`: El contenido de un archivo de evento no es el que su nombre registra.
- `RECORD_NONCANONICAL`: Un archivo de evento no está en forma canónica, así que no se puede confiar en su resumen.
- `RECORD_FORK`: Dos eventos ocupan el mismo lugar de un flujo: dos clones escribieron ahí.
- `RECORD_TRANSITION_INVALID`: Un evento está donde la tabla de transiciones no lo permite.
- `ATTEMPT_ENDED`: El registro termina un intento que no está abierto.
- `RECORD_SIGNATURE_INVALID`: El evento de una persona no está firmado con la llave y el rol que la política da a quien firma.
- `RECORD_VERSION_UNKNOWN`: Un evento no es de un esquema que esta versión de Fabrewk conozca.
- `RECORD_ID_COLLISION`: Dos etapas o dos tareas recibieron el mismo identificador.
- `RECORD_ROLLBACK`: El registro perdió eventos que tenía antes: un retroceso.
- `MARK_INVALID`: La marca del registro de este equipo (local/cache/heads.json) está dañada o nombra un evento que el registro no tiene en ese lugar.
- `CHECK_UNKNOWN`: Una verificación no pudo correr, así que su resultado es desconocido, y un resultado desconocido nunca es un pase.
- `DOMAIN_NOT_IGNORED`: El repositorio del producto no ignora .brewstillery/, así que un commit ahí lo publicaría.
- `NOT_A_REPOSITORY`: Esta no es la raíz del árbol de trabajo principal del repositorio.
- `HEAD_DETACHED`: El head de Git no nombra ninguna rama, así que no hay rama del registro.
- `PRIVATE_FOLDER_PERMISSIONS`: La carpeta privada da acceso a alguien más que su dueño, así que Fabrewk no la lee.
- `SETTINGS_INVALID`: Un archivo de ajustes no se lee o no valida.
- `LOCK_HELD`: Otro comando de Fabrewk tiene el candado del registro de este repositorio, u otra tarea está en ejecución: un escritor y una ejecución a la vez.
- `RECORD_HEAD_MOVED`: Algo escribió en el registro sin su candado mientras corría este comando; este comando no escribió nada.
- `RECORD_COMMIT_RACE`: La rama se movió mientras Fabrewk confirmaba el registro; sus eventos están escritos pero no confirmados.
- `TOOL_FAILED`: Una herramienta externa falló; lo que imprimió se guarda como evidencia y nunca se muestra aquí.
- `TOOL_MISSING`: Una herramienta que esto necesita no está en este equipo.

## `fabrewk cut <cut> [--report] [--json]`

Registra el corte de la fórmula aprobada que abre el integrador, o con --report el corte en curso terminado, para la auditoría del maestro; no autoriza nada.

- `<cut>`: El corte, por el identificador que da su título en FORMULA.md (como 1a).
- `--report`: Reporta terminado el corte en curso, para la auditoría del maestro; sin ella, el corte se abre.
- `--json`: Da la salida como un solo documento JSON con un campo schema.
- `--help`: Muestra esta ayuda.

Movimientos que puede causar: `cut-recorded` (corte registrado).

Documentos con --json: `fabrewk.cut/1`

Rechazos

- `FORMULA_UNAPPROVED`: La fórmula no es el texto que un maestro aprobó por última vez: cambió, o nunca se aprobó.
- `CUT_UNKNOWN`: Ningún título de la fórmula aprobada nombra ese corte.
- `MOVE_NOT_ALLOWED`: La tabla de transiciones no permite este movimiento desde el estado del sujeto.
- `SUBAGENT_OUTSIDE`: Un subagente de la carpeta de la herramienta nombra un campo que el adaptador no conoce, una extensión o un modo que el marco nunca permite, o herramientas, un modelo o un modo que el marco deja fuera, o no hay marco adoptado para su herramienta; o un subagente del corte anterior sigue ahí cuando se abre el siguiente.
- `RECORD_ABSENT`: Aquí no hay registro.
- `INSTALLATION_INCOMPLETE`: Aquí empezó un apply que no terminó, así que ningún otro comando puede escribir hasta que termine.
- `POLICY_ABSENT`: No hay una política adoptada, así que no hay configuración efectiva ni mantenedores.
- `RECORD_BROKEN`: El registro está roto: sus archivos no forman una sola cadena sin cortes.
- `RECORD_DIGEST_MISMATCH`: El contenido de un archivo de evento no es el que su nombre registra.
- `RECORD_NONCANONICAL`: Un archivo de evento no está en forma canónica, así que no se puede confiar en su resumen.
- `RECORD_FORK`: Dos eventos ocupan el mismo lugar de un flujo: dos clones escribieron ahí.
- `RECORD_TRANSITION_INVALID`: Un evento está donde la tabla de transiciones no lo permite.
- `ATTEMPT_ENDED`: El registro termina un intento que no está abierto.
- `RECORD_SIGNATURE_INVALID`: El evento de una persona no está firmado con la llave y el rol que la política da a quien firma.
- `RECORD_VERSION_UNKNOWN`: Un evento no es de un esquema que esta versión de Fabrewk conozca.
- `RECORD_ID_COLLISION`: Dos etapas o dos tareas recibieron el mismo identificador.
- `RECORD_ROLLBACK`: El registro perdió eventos que tenía antes: un retroceso.
- `MARK_INVALID`: La marca del registro de este equipo (local/cache/heads.json) está dañada o nombra un evento que el registro no tiene en ese lugar.
- `CHECK_UNKNOWN`: Una verificación no pudo correr, así que su resultado es desconocido, y un resultado desconocido nunca es un pase.
- `DOMAIN_NOT_IGNORED`: El repositorio del producto no ignora .brewstillery/, así que un commit ahí lo publicaría.
- `NOT_A_REPOSITORY`: Esta no es la raíz del árbol de trabajo principal del repositorio.
- `HEAD_DETACHED`: El head de Git no nombra ninguna rama, así que no hay rama del registro.
- `PRIVATE_FOLDER_PERMISSIONS`: La carpeta privada da acceso a alguien más que su dueño, así que Fabrewk no la lee.
- `SETTINGS_INVALID`: Un archivo de ajustes no se lee o no valida.
- `LOCK_HELD`: Otro comando de Fabrewk tiene el candado del registro de este repositorio, u otra tarea está en ejecución: un escritor y una ejecución a la vez.
- `RECORD_HEAD_MOVED`: Algo escribió en el registro sin su candado mientras corría este comando; este comando no escribió nada.
- `RECORD_COMMIT_RACE`: La rama se movió mientras Fabrewk confirmaba el registro; sus eventos están escritos pero no confirmados.
- `TOOL_FAILED`: Una herramienta externa falló; lo que imprimió se guarda como evidencia y nunca se muestra aquí.
- `TOOL_MISSING`: Una herramienta que esto necesita no está en este equipo.

## `fabrewk audit <cut> --verdict <verdict> --say <words> [--say-lang <tag>] [--json]`

Un maestro acepta el corte que el integrador reportó terminado, lo rechaza o pide cambios, diciendo por qué; un corte se abre solo cuando el anterior está aceptado.

- `<cut>`: El corte, por el identificador que da su título en FORMULA.md (como 1a).
- `--verdict <verdict>`: El veredicto del maestro sobre el corte reportado: accept para aceptarlo, reject para rechazarlo o changes para pedir cambios.
- `--say <words>`: Tus propias palabras para esta decisión, guardadas tal cual y firmadas. Se rechazan las copiadas de un ejemplo, como «Estoy de acuerdo.». Si faltan en una terminal, se piden. Un agente las da solo para llevar el movimiento de una persona: las que esa persona dijo en el chat o en el fermento, tal cual; el agente SSH lo firma entonces, una vez que la persona confirma el uso de su llave.
- `--say-lang <tag>`: La etiqueta de idioma de tus palabras; por omisión, tu languages.agentInteraction.
- `--json`: Da la salida como un solo documento JSON con un campo schema.
- `--help`: Muestra esta ayuda.

Tus palabras: Dicen por qué aceptas el corte, lo rechazas o pides cambios y, si pides cambios, qué cambiar. El registro las guarda tal cual, firmadas con tu llave, con tu veredicto; el integrador trabaja a partir de ellas.

Movimientos que puede causar: `cut-audited` (corte auditado).

Documentos con --json: `fabrewk.audited/1`

Rechazos

- `AGENT_ENVIRONMENT`: Esto corre dentro de una extensión, que nunca lleva el movimiento de una persona, o dentro de un agente para una instalación, que la persona hace en su propia terminal; sus marcadores están en el entorno. El control es cooperativo: un proceso puede limpiar su entorno.
- `FORMULA_UNAPPROVED`: La fórmula no es el texto que un maestro aprobó por última vez: cambió, o nunca se aprobó.
- `MOVE_NOT_ALLOWED`: La tabla de transiciones no permite este movimiento desde el estado del sujeto.
- `ROLE_FORBIDDEN`: La llave que firma este movimiento, o el mantenedor que nombra una propuesta desde el chat, no tiene en la política ningún rol que pueda hacerlo.
- `WORDS_MISSING`: Un movimiento de persona necesita tus propias palabras, dadas con --say: no vacías y en texto UTF-8 válido.
- `WORDS_COPIED`: Las palabras dadas son el ejemplo que imprime la ayuda, no las tuyas.
- `SIGNATURE_UNCONFIRMED`: El movimiento que lleva un agente lo firma solo el agente SSH, y no dio ninguna firma: no se alcanza ningún agente SSH (SSH_AUTH_SOCK), no tiene la llave con que firma Git, o no se confirmó el uso de la llave.
- `RECORD_ABSENT`: Aquí no hay registro.
- `INSTALLATION_INCOMPLETE`: Aquí empezó un apply que no terminó, así que ningún otro comando puede escribir hasta que termine.
- `POLICY_ABSENT`: No hay una política adoptada, así que no hay configuración efectiva ni mantenedores.
- `RECORD_BROKEN`: El registro está roto: sus archivos no forman una sola cadena sin cortes.
- `RECORD_DIGEST_MISMATCH`: El contenido de un archivo de evento no es el que su nombre registra.
- `RECORD_NONCANONICAL`: Un archivo de evento no está en forma canónica, así que no se puede confiar en su resumen.
- `RECORD_FORK`: Dos eventos ocupan el mismo lugar de un flujo: dos clones escribieron ahí.
- `RECORD_TRANSITION_INVALID`: Un evento está donde la tabla de transiciones no lo permite.
- `ATTEMPT_ENDED`: El registro termina un intento que no está abierto.
- `RECORD_SIGNATURE_INVALID`: El evento de una persona no está firmado con la llave y el rol que la política da a quien firma.
- `RECORD_VERSION_UNKNOWN`: Un evento no es de un esquema que esta versión de Fabrewk conozca.
- `RECORD_ID_COLLISION`: Dos etapas o dos tareas recibieron el mismo identificador.
- `RECORD_ROLLBACK`: El registro perdió eventos que tenía antes: un retroceso.
- `MARK_INVALID`: La marca del registro de este equipo (local/cache/heads.json) está dañada o nombra un evento que el registro no tiene en ese lugar.
- `CHECK_UNKNOWN`: Una verificación no pudo correr, así que su resultado es desconocido, y un resultado desconocido nunca es un pase.
- `DOMAIN_NOT_IGNORED`: El repositorio del producto no ignora .brewstillery/, así que un commit ahí lo publicaría.
- `NOT_A_REPOSITORY`: Esta no es la raíz del árbol de trabajo principal del repositorio.
- `HEAD_DETACHED`: El head de Git no nombra ninguna rama, así que no hay rama del registro.
- `PRIVATE_FOLDER_PERMISSIONS`: La carpeta privada da acceso a alguien más que su dueño, así que Fabrewk no la lee.
- `SETTINGS_INVALID`: Un archivo de ajustes no se lee o no valida.
- `LOCK_HELD`: Otro comando de Fabrewk tiene el candado del registro de este repositorio, u otra tarea está en ejecución: un escritor y una ejecución a la vez.
- `RECORD_HEAD_MOVED`: Algo escribió en el registro sin su candado mientras corría este comando; este comando no escribió nada.
- `RECORD_COMMIT_RACE`: La rama se movió mientras Fabrewk confirmaba el registro; sus eventos están escritos pero no confirmados.
- `TOOL_FAILED`: Una herramienta externa falló; lo que imprimió se guarda como evidencia y nunca se muestra aquí.
- `TOOL_MISSING`: Una herramienta que esto necesita no está en este equipo.

## `fabrewk machine <file> [--say <words>] [--say-lang <tag>] [--json]`

Muestra lo que Fabrewk escribiría en la carpeta privada de este equipo a partir del archivo dado; con las palabras de un maestro, lo escribe con su confirmación firmada.

- `<file>`: El archivo del equipo que propone el integrador, fuera del repositorio.
- `--say <words>`: Tus propias palabras para esta decisión, guardadas tal cual y firmadas. Se rechazan las copiadas de un ejemplo, como «Estoy de acuerdo.». Si faltan en una terminal, se piden. Un agente las da solo para llevar el movimiento de una persona: las que esa persona dijo en el chat o en el fermento, tal cual; el agente SSH lo firma entonces, una vez que la persona confirma el uso de su llave.
- `--say-lang <tag>`: La etiqueta de idioma de tus palabras; por omisión, tu languages.agentInteraction.
- `--json`: Da la salida como un solo documento JSON con un campo schema.
- `--help`: Muestra esta ayuda.

Tus palabras: Dicen que confirmas los datos de este equipo como se muestran. La carpeta privada las guarda tal cual, firmadas con tu llave, junto al archivo; nada va al registro del proyecto.

Movimientos que puede causar: ninguno.

Documentos con --json: `fabrewk.machine/1`

Rechazos

- `AGENT_ENVIRONMENT`: Esto corre dentro de una extensión, que nunca lleva el movimiento de una persona, o dentro de un agente para una instalación, que la persona hace en su propia terminal; sus marcadores están en el entorno. El control es cooperativo: un proceso puede limpiar su entorno.
- `POLICY_ABSENT`: No hay una política adoptada, así que no hay configuración efectiva ni mantenedores.
- `SETTINGS_INVALID`: Un archivo de ajustes no se lee o no valida.
- `PRIVATE_FOLDER_PERMISSIONS`: La carpeta privada da acceso a alguien más que su dueño, así que Fabrewk no la lee.
- `ROLE_FORBIDDEN`: La llave que firma este movimiento, o el mantenedor que nombra una propuesta desde el chat, no tiene en la política ningún rol que pueda hacerlo.
- `WORDS_MISSING`: Un movimiento de persona necesita tus propias palabras, dadas con --say: no vacías y en texto UTF-8 válido.
- `WORDS_COPIED`: Las palabras dadas son el ejemplo que imprime la ayuda, no las tuyas.
- `SIGNATURE_UNCONFIRMED`: El movimiento que lleva un agente lo firma solo el agente SSH, y no dio ninguna firma: no se alcanza ningún agente SSH (SSH_AUTH_SOCK), no tiene la llave con que firma Git, o no se confirmó el uso de la llave.
- `MACHINE_CHANGED`: El archivo dado no es el que se mostró antes de las palabras del maestro: confirmarlo firmaría lo que no vio.
- `TOOL_FAILED`: Una herramienta externa falló; lo que imprimió se guarda como evidencia y nunca se muestra aquí.
- `TOOL_MISSING`: Una herramienta que esto necesita no está en este equipo.

## `fabrewk discard <proposal> --say <words> [--say-lang <tag>] [--json]`

Un maestro descarta una propuesta pendiente, diciendo por qué.

- `<proposal>`: La propuesta, por su identificador (p-…).
- `--say <words>`: Tus propias palabras para esta decisión, guardadas tal cual y firmadas. Se rechazan las copiadas de un ejemplo, como «Estoy de acuerdo.». Si faltan en una terminal, se piden. Un agente las da solo para llevar el movimiento de una persona: las que esa persona dijo en el chat o en el fermento, tal cual; el agente SSH lo firma entonces, una vez que la persona confirma el uso de su llave.
- `--say-lang <tag>`: La etiqueta de idioma de tus palabras; por omisión, tu languages.agentInteraction.
- `--json`: Da la salida como un solo documento JSON con un campo schema.
- `--help`: Muestra esta ayuda.

Tus palabras: Dicen por qué descartas la propuesta. El registro las guarda tal cual, firmadas con tu llave, con el descarte; el siguiente barrido ya no la muestra.

Movimientos que puede causar: `proposal-discarded` (propuesta descartada).

Documentos con --json: `fabrewk.discarded/2`

Rechazos

- `AGENT_ENVIRONMENT`: Esto corre dentro de una extensión, que nunca lleva el movimiento de una persona, o dentro de un agente para una instalación, que la persona hace en su propia terminal; sus marcadores están en el entorno. El control es cooperativo: un proceso puede limpiar su entorno.
- `PROPOSAL_UNKNOWN`: Ninguna propuesta del registro tiene ese identificador.
- `MOVE_NOT_ALLOWED`: La tabla de transiciones no permite este movimiento desde el estado del sujeto.
- `ROLE_FORBIDDEN`: La llave que firma este movimiento, o el mantenedor que nombra una propuesta desde el chat, no tiene en la política ningún rol que pueda hacerlo.
- `WORDS_MISSING`: Un movimiento de persona necesita tus propias palabras, dadas con --say: no vacías y en texto UTF-8 válido.
- `WORDS_COPIED`: Las palabras dadas son el ejemplo que imprime la ayuda, no las tuyas.
- `SIGNATURE_UNCONFIRMED`: El movimiento que lleva un agente lo firma solo el agente SSH, y no dio ninguna firma: no se alcanza ningún agente SSH (SSH_AUTH_SOCK), no tiene la llave con que firma Git, o no se confirmó el uso de la llave.
- `RECORD_ABSENT`: Aquí no hay registro.
- `INSTALLATION_INCOMPLETE`: Aquí empezó un apply que no terminó, así que ningún otro comando puede escribir hasta que termine.
- `POLICY_ABSENT`: No hay una política adoptada, así que no hay configuración efectiva ni mantenedores.
- `RECORD_BROKEN`: El registro está roto: sus archivos no forman una sola cadena sin cortes.
- `RECORD_DIGEST_MISMATCH`: El contenido de un archivo de evento no es el que su nombre registra.
- `RECORD_NONCANONICAL`: Un archivo de evento no está en forma canónica, así que no se puede confiar en su resumen.
- `RECORD_FORK`: Dos eventos ocupan el mismo lugar de un flujo: dos clones escribieron ahí.
- `RECORD_TRANSITION_INVALID`: Un evento está donde la tabla de transiciones no lo permite.
- `ATTEMPT_ENDED`: El registro termina un intento que no está abierto.
- `RECORD_SIGNATURE_INVALID`: El evento de una persona no está firmado con la llave y el rol que la política da a quien firma.
- `RECORD_VERSION_UNKNOWN`: Un evento no es de un esquema que esta versión de Fabrewk conozca.
- `RECORD_ID_COLLISION`: Dos etapas o dos tareas recibieron el mismo identificador.
- `RECORD_ROLLBACK`: El registro perdió eventos que tenía antes: un retroceso.
- `MARK_INVALID`: La marca del registro de este equipo (local/cache/heads.json) está dañada o nombra un evento que el registro no tiene en ese lugar.
- `CHECK_UNKNOWN`: Una verificación no pudo correr, así que su resultado es desconocido, y un resultado desconocido nunca es un pase.
- `DOMAIN_NOT_IGNORED`: El repositorio del producto no ignora .brewstillery/, así que un commit ahí lo publicaría.
- `NOT_A_REPOSITORY`: Esta no es la raíz del árbol de trabajo principal del repositorio.
- `HEAD_DETACHED`: El head de Git no nombra ninguna rama, así que no hay rama del registro.
- `PRIVATE_FOLDER_PERMISSIONS`: La carpeta privada da acceso a alguien más que su dueño, así que Fabrewk no la lee.
- `SETTINGS_INVALID`: Un archivo de ajustes no se lee o no valida.
- `LOCK_HELD`: Otro comando de Fabrewk tiene el candado del registro de este repositorio, u otra tarea está en ejecución: un escritor y una ejecución a la vez.
- `RECORD_HEAD_MOVED`: Algo escribió en el registro sin su candado mientras corría este comando; este comando no escribió nada.
- `RECORD_COMMIT_RACE`: La rama se movió mientras Fabrewk confirmaba el registro; sus eventos están escritos pero no confirmados.
- `TOOL_FAILED`: Una herramienta externa falló; lo que imprimió se guarda como evidencia y nunca se muestra aquí.
- `TOOL_MISSING`: Una herramienta que esto necesita no está en este equipo.

## `fabrewk approve <proposal> --say <words> [--say-lang <tag>] [--json]`

Un maestro aprueba una propuesta, que aplica su edición y hace commit del alambique o de la fórmula solos, o aprueba el alambique o la fórmula como están, diciendo por qué.

- `<proposal>`: Una propuesta, por su identificador (p-…), o la palabra alambique o formula.
- `--say <words>`: Tus propias palabras para esta decisión, guardadas tal cual y firmadas. Se rechazan las copiadas de un ejemplo, como «Estoy de acuerdo.». Si faltan en una terminal, se piden. Un agente las da solo para llevar el movimiento de una persona: las que esa persona dijo en el chat o en el fermento, tal cual; el agente SSH lo firma entonces, una vez que la persona confirma el uso de su llave.
- `--say-lang <tag>`: La etiqueta de idioma de tus palabras; por omisión, tu languages.agentInteraction.
- `--json`: Da la salida como un solo documento JSON con un campo schema.
- `--help`: Muestra esta ayuda.

Tus palabras: Dicen por qué apruebas la propuesta, el alambique o la fórmula. El registro las guarda tal cual, firmadas con tu llave, como la decisión que hizo de ese texto el vigente.

Movimientos que puede causar: `proposal-incorporated` (propuesta incorporada), `direct-edit-approved` (edición directa aprobada), `alambique-baseline` (base del alambique), `formula-approved` (fórmula aprobada).

Documentos con --json: `fabrewk.approved/2`

Rechazos

- `AGENT_ENVIRONMENT`: Esto corre dentro de una extensión, que nunca lleva el movimiento de una persona, o dentro de un agente para una instalación, que la persona hace en su propia terminal; sus marcadores están en el entorno. El control es cooperativo: un proceso puede limpiar su entorno.
- `PROPOSAL_UNKNOWN`: Ninguna propuesta del registro tiene ese identificador.
- `MOVE_NOT_ALLOWED`: La tabla de transiciones no permite este movimiento desde el estado del sujeto.
- `ROLE_FORBIDDEN`: La llave que firma este movimiento, o el mantenedor que nombra una propuesta desde el chat, no tiene en la política ningún rol que pueda hacerlo.
- `WORDS_MISSING`: Un movimiento de persona necesita tus propias palabras, dadas con --say: no vacías y en texto UTF-8 válido.
- `WORDS_COPIED`: Las palabras dadas son el ejemplo que imprime la ayuda, no las tuyas.
- `PROPOSAL_STALE`: Otra propuesta cambió las reglas del proyecto desde entonces, o el texto redactado no da el resultado que predice.
- `ALAMBIQUE_CHANGED`: El alambique, en el árbol de trabajo, en el índice o en el último commit, no es el texto del que se redactó la propuesta.
- `ALAMBIQUE_UNAPPROVED`: El alambique no es el texto que un maestro aprobó por última vez: cambió a mano, o nunca se aprobó.
- `ALAMBIQUE_MISSING`: No hay ALAMBIQUE.md, o no es un archivo regular al que se llegue sin enlaces, o no es texto válido.
- `FORMULA_CHANGED`: La fórmula, en el árbol de trabajo, en el índice o en el último commit, no es el texto desde el que se redactó la propuesta.
- `FORMULA_UNAPPROVED`: La fórmula no es el texto que un maestro aprobó por última vez: cambió, o nunca se aprobó.
- `FORMULA_MISSING`: No hay FORMULA.md, o no es un archivo regular al que se llega sin un enlace, o no es texto válido.
- `UNIT_AMBIGUOUS`: Una unidad de la edición está dos veces o ninguna en el alambique, o dos unidades se traslapan, o una regla que quita no existe.
- `SIGNATURE_UNCONFIRMED`: El movimiento que lleva un agente lo firma solo el agente SSH, y no dio ninguna firma: no se alcanza ningún agente SSH (SSH_AUTH_SOCK), no tiene la llave con que firma Git, o no se confirmó el uso de la llave.
- `RECORD_ABSENT`: Aquí no hay registro.
- `INSTALLATION_INCOMPLETE`: Aquí empezó un apply que no terminó, así que ningún otro comando puede escribir hasta que termine.
- `POLICY_ABSENT`: No hay una política adoptada, así que no hay configuración efectiva ni mantenedores.
- `RECORD_BROKEN`: El registro está roto: sus archivos no forman una sola cadena sin cortes.
- `RECORD_DIGEST_MISMATCH`: El contenido de un archivo de evento no es el que su nombre registra.
- `RECORD_NONCANONICAL`: Un archivo de evento no está en forma canónica, así que no se puede confiar en su resumen.
- `RECORD_FORK`: Dos eventos ocupan el mismo lugar de un flujo: dos clones escribieron ahí.
- `RECORD_TRANSITION_INVALID`: Un evento está donde la tabla de transiciones no lo permite.
- `ATTEMPT_ENDED`: El registro termina un intento que no está abierto.
- `RECORD_SIGNATURE_INVALID`: El evento de una persona no está firmado con la llave y el rol que la política da a quien firma.
- `RECORD_VERSION_UNKNOWN`: Un evento no es de un esquema que esta versión de Fabrewk conozca.
- `RECORD_ID_COLLISION`: Dos etapas o dos tareas recibieron el mismo identificador.
- `RECORD_ROLLBACK`: El registro perdió eventos que tenía antes: un retroceso.
- `MARK_INVALID`: La marca del registro de este equipo (local/cache/heads.json) está dañada o nombra un evento que el registro no tiene en ese lugar.
- `CHECK_UNKNOWN`: Una verificación no pudo correr, así que su resultado es desconocido, y un resultado desconocido nunca es un pase.
- `DOMAIN_NOT_IGNORED`: El repositorio del producto no ignora .brewstillery/, así que un commit ahí lo publicaría.
- `NOT_A_REPOSITORY`: Esta no es la raíz del árbol de trabajo principal del repositorio.
- `HEAD_DETACHED`: El head de Git no nombra ninguna rama, así que no hay rama del registro.
- `PRIVATE_FOLDER_PERMISSIONS`: La carpeta privada da acceso a alguien más que su dueño, así que Fabrewk no la lee.
- `SETTINGS_INVALID`: Un archivo de ajustes no se lee o no valida.
- `LOCK_HELD`: Otro comando de Fabrewk tiene el candado del registro de este repositorio, u otra tarea está en ejecución: un escritor y una ejecución a la vez.
- `RECORD_HEAD_MOVED`: Algo escribió en el registro sin su candado mientras corría este comando; este comando no escribió nada.
- `RECORD_COMMIT_RACE`: La rama se movió mientras Fabrewk confirmaba el registro; sus eventos están escritos pero no confirmados.
- `TOOL_FAILED`: Una herramienta externa falló; lo que imprimió se guarda como evidencia y nunca se muestra aquí.
- `TOOL_MISSING`: Una herramienta que esto necesita no está en este equipo.

## `fabrewk close <stage> --say <words> [--say-lang <tag>] [--json]`

Un maestro, o un agente dentro de la fórmula aprobada, cierra una etapa autorizada cuando todas sus tareas terminaron, cada fermento se barrió después de la última, el alambique es el aprobado por última vez y el registro está confirmado.

- `<stage>`: La etapa, por su identificador (s-…).
- `--say <words>`: Tus propias palabras para esta decisión, guardadas tal cual y firmadas. Se rechazan las copiadas de un ejemplo, como «Estoy de acuerdo.». Si faltan en una terminal, se piden. Un agente las da solo para llevar el movimiento de una persona: las que esa persona dijo en el chat o en el fermento, tal cual; el agente SSH lo firma entonces, una vez que la persona confirma el uso de su llave.
- `--say-lang <tag>`: La etiqueta de idioma de tus palabras; por omisión, tu languages.agentInteraction.
- `--json`: Da la salida como un solo documento JSON con un campo schema.
- `--help`: Muestra esta ayuda.

Tus palabras: Dicen por qué cierras la etapa. El registro las guarda tal cual, firmadas con tu llave, con el cierre. Un agente dentro de la fórmula aprobada cierra sin ellas.

Movimientos que puede causar: `stage-closed` (etapa cerrada).

Documentos con --json: `fabrewk.closed/2`

Rechazos

- `AGENT_ENVIRONMENT`: Esto corre dentro de una extensión, que nunca lleva el movimiento de una persona, o dentro de un agente para una instalación, que la persona hace en su propia terminal; sus marcadores están en el entorno. El control es cooperativo: un proceso puede limpiar su entorno.
- `MOVE_NOT_ALLOWED`: La tabla de transiciones no permite este movimiento desde el estado del sujeto.
- `ROLE_FORBIDDEN`: La llave que firma este movimiento, o el mantenedor que nombra una propuesta desde el chat, no tiene en la política ningún rol que pueda hacerlo.
- `WORDS_MISSING`: Un movimiento de persona necesita tus propias palabras, dadas con --say: no vacías y en texto UTF-8 válido.
- `WORDS_COPIED`: Las palabras dadas son el ejemplo que imprime la ayuda, no las tuyas.
- `BOUND_EXCEEDED`: El movimiento sale de lo que la fórmula aprobada deja hacer a un agente: no hay un corte en curso, o el movimiento pasa un límite de la fase del corte, que el detalle nombra.
- `STAGE_OPEN_TASKS`: Una tarea de la etapa no ha terminado: no está ni integrada ni rechazada.
- `SWEEP_MISSING`: El fermento de un mantenedor no se barrió después de que terminó la última tarea de la etapa.
- `ALAMBIQUE_UNAPPROVED`: El alambique no es el texto que un maestro aprobó por última vez: cambió a mano, o nunca se aprobó.
- `FORMULA_UNAPPROVED`: La fórmula no es el texto que un maestro aprobó por última vez: cambió, o nunca se aprobó.
- `RECORD_UNCOMMITTED`: Algunos archivos del registro no están confirmados en la rama del registro.
- `SIGNATURE_UNCONFIRMED`: El movimiento que lleva un agente lo firma solo el agente SSH, y no dio ninguna firma: no se alcanza ningún agente SSH (SSH_AUTH_SOCK), no tiene la llave con que firma Git, o no se confirmó el uso de la llave.
- `RECORD_ABSENT`: Aquí no hay registro.
- `INSTALLATION_INCOMPLETE`: Aquí empezó un apply que no terminó, así que ningún otro comando puede escribir hasta que termine.
- `POLICY_ABSENT`: No hay una política adoptada, así que no hay configuración efectiva ni mantenedores.
- `RECORD_BROKEN`: El registro está roto: sus archivos no forman una sola cadena sin cortes.
- `RECORD_DIGEST_MISMATCH`: El contenido de un archivo de evento no es el que su nombre registra.
- `RECORD_NONCANONICAL`: Un archivo de evento no está en forma canónica, así que no se puede confiar en su resumen.
- `RECORD_FORK`: Dos eventos ocupan el mismo lugar de un flujo: dos clones escribieron ahí.
- `RECORD_TRANSITION_INVALID`: Un evento está donde la tabla de transiciones no lo permite.
- `ATTEMPT_ENDED`: El registro termina un intento que no está abierto.
- `RECORD_SIGNATURE_INVALID`: El evento de una persona no está firmado con la llave y el rol que la política da a quien firma.
- `RECORD_VERSION_UNKNOWN`: Un evento no es de un esquema que esta versión de Fabrewk conozca.
- `RECORD_ID_COLLISION`: Dos etapas o dos tareas recibieron el mismo identificador.
- `RECORD_ROLLBACK`: El registro perdió eventos que tenía antes: un retroceso.
- `MARK_INVALID`: La marca del registro de este equipo (local/cache/heads.json) está dañada o nombra un evento que el registro no tiene en ese lugar.
- `CHECK_UNKNOWN`: Una verificación no pudo correr, así que su resultado es desconocido, y un resultado desconocido nunca es un pase.
- `DOMAIN_NOT_IGNORED`: El repositorio del producto no ignora .brewstillery/, así que un commit ahí lo publicaría.
- `NOT_A_REPOSITORY`: Esta no es la raíz del árbol de trabajo principal del repositorio.
- `HEAD_DETACHED`: El head de Git no nombra ninguna rama, así que no hay rama del registro.
- `PRIVATE_FOLDER_PERMISSIONS`: La carpeta privada da acceso a alguien más que su dueño, así que Fabrewk no la lee.
- `SETTINGS_INVALID`: Un archivo de ajustes no se lee o no valida.
- `LOCK_HELD`: Otro comando de Fabrewk tiene el candado del registro de este repositorio, u otra tarea está en ejecución: un escritor y una ejecución a la vez.
- `RECORD_HEAD_MOVED`: Algo escribió en el registro sin su candado mientras corría este comando; este comando no escribió nada.
- `RECORD_COMMIT_RACE`: La rama se movió mientras Fabrewk confirmaba el registro; sus eventos están escritos pero no confirmados.
- `TOOL_FAILED`: Una herramienta externa falló; lo que imprimió se guarda como evidencia y nunca se muestra aquí.
- `TOOL_MISSING`: Una herramienta que esto necesita no está en este equipo.

## El programa solo

- `fabrewk --help`: Muestra esta ayuda.
- `fabrewk --version`: Muestra la versión de Fabrewk.

Documentos con --json: `fabrewk.refused/1`, `fabrewk.usage/1`, `fabrewk.internal/1`, `fabrewk.version/1`

Forma compacta (--compact), con la etiqueta y los campos de cada línea; un campo escrito como un punto es la entrada misma, y uno que pasa por * es una lista:

- `fabrewk.refused/1` `refused`: code path detail run
- `fabrewk.usage/1` `usage`: message run
- `fabrewk.internal/1` `internal`: path

## Estados de salida

- `0`: hecho.
- `1`: rechazado: se imprimió un código, con su razón y el siguiente paso; un rechazo después de escribir los eventos del comando dice qué dejó.
- `2`: error de uso: no se aceptó la línea de comandos.
- `3`: la verificación encontró un problema.
- `4`: la corrida se detuvo y espera a una persona: la tarea está detenida.
- `10`: la extensión no soporta el protocolo de esta versión de Fabrewk.
- `70`: error interno.
