MAESTRO:

1. Extensiones globales y del equipo. Al analizar el alambique y la fórmula de un proyecto, los agentes me proponen qué extensiones del arnés le convienen como globales: skills, servidores MCP, plugins, hooks y cualquier otra que las herramientas carguen. Las que yo apruebe viajan a los remotos con el proyecto, para que un equipo que lo reciba se acople a ellas de inmediato, sin pasos manuales, en la herramienta que use. Después, cada equipo decide si su plataforma se beneficia de otras propias; esas son solo de ese equipo y no viajan. Lo que una extensión necesita para funcionar en un equipo, como credenciales, tokens, rutas o límites de su hardware, nunca viaja con ella: cada equipo lo pone por su cuenta. Las extensiones que hoy mezclan el método con datos de esta máquina se separan en esas dos partes.


AGENTE:

## Respuesta del integrador

**1. Extensiones globales, que viajan con el proyecto, y extensiones del equipo, que no viajan; lo que cada extensión necesita en un equipo nunca viaja**

Leo «equipo» como lo usa el alambique: la máquina de cada quien (6.51), con su plataforma y su hardware. Tu idea tiene cinco partes y las ordeno así. Primera: extensión es todo lo que una herramienta de agentes carga además de su modelo (skills, servidores MCP, plugins, hooks y cualquier otra), no solo skills, como dice hoy el 6.38. Segunda: las globales las propone el agente al incorporar el proyecto y en cada barrido, a partir del alambique y la fórmula, evaluadas en permisos, procedencia, versiones y efectos; tú apruebas cuáles entran, fijas en la versión que aprobaste. Tercera: viajan con el proyecto y un equipo que lo clona queda acoplado de inmediato, en Claude Code, en Codex o en la herramienta que use, porque Fabrewk escribe los archivos que cada una exige para cargarlas. Dos precisiones que añado y te pido confirmar: Fabrewk no salta la confirmación de seguridad que una herramienta pide por su cuenta (Claude Code, por ejemplo, pregunta si confías en la carpeta antes de correr sus hooks o sus MCP), así que «sin pasos manuales» quiere decir sin instalar ni configurar nada, no sin esa confirmación; y propongo que las globales que no son skills se declaren en el settings del proyecto, de modo que aprobarlas sea adoptar esa política con tu firma, como ya pasa con los permisos. Cuarta: las del equipo son de su dueño, no viajan, nunca amplían permisos ni cambian reglas, y Fabrewk solo las muestra y avisa si una choca con una global. Quinta: credenciales, tokens, rutas, versiones instaladas y límites de hardware nunca viajan; la global dice qué necesita, cada equipo lo pone, y Fabrewk dice qué falta sin ver ningún secreto. Las que hoy mezclan ambas cosas se parten: aquí son verify-part y codex-review, que fijan los 7.3 GB de memoria de esta máquina, sus topes de 2 y 3 GB, el toolchain y las rutas de Fedora; el método queda global y esos datos pasan a ser lecciones de este equipo (6.51).

Destino: El alambique: la sección 2, para que fuera del dominio quepan los archivos con que cada herramienta carga las extensiones globales; el punto 6.38, extensiones controladas, que pasa de skills a toda extensión con sus dos alcances; y el 6.51, carpeta privada, que guarda lo que una extensión necesita en ese equipo. Después, la regla R1 del proyecto, que hoy solo admite AGENTS.md y CLAUDE.md fuera del dominio, y la fórmula: una subfase propia, que te propondré una vez aprobado esto, para construirlo y partir verify-part y codex-review.

### Propuestas para un maestro

**Punto 1: una propuesta para el alambique**

Lo que cambia:

La sección 2, reemplazada completa:

```
## 2. Estructura de Fabrewk en cada repositorio

Igual en el repositorio de Fabrewk y en cada repositorio al que sirva [decidido]:

- `.brewstillery/` es el único directorio de todo lo que Fabrewk trabaja en un repositorio: evidencia, settings y directorios de soporte. Es oculto, como `.github/`, para no llenar la raíz de lo que los mantenedores no quieran ahí. Fuera de él solo quedan los archivos que las herramientas exigen: en la raíz, `AGENTS.md` y `CLAUDE.md`, que apuntan a `.brewstillery/STATUS.md`, y, en el lugar que cada herramienta pida, los que cargan las extensiones globales (6.38); todos declarados y mínimos; si el proyecto ya tiene `AGENTS.md`, Fabrewk le añade una referencia delimitada sin reemplazarlo. Las reglas de trabajo que Fabrewk administra para los agentes viven en `.brewstillery/RULES.md`, que Fabrewk genera y nadie edita a mano, no en esos archivos. En el repositorio de Fabrewk, su código es el producto y vive en la raíz; `.brewstillery/` es su dominio de desarrollo.
- `.brewstillery/STATUS.md` existe siempre y es lo primero que lee cualquier agente para saber el estado del desarrollo. El `AGENTS.md` de la raíz lo llama cuando Fabrewk ya es el integrador del proyecto. En el bootstrap de Fabrewk, `STATUS.md` indica leer primero este alambique.
- `.brewstillery/ALAMBIQUE.md` es el único alambique del proyecto: lo que el proyecto debe ser, aprobado por sus maestros, con títulos y numeración estables, sin settings ni zona de respuestas.
- `.brewstillery/FORMULA.md` es la fórmula del proyecto: la hoja de ruta de fases, subfases y cortes que el agente integrador propone a partir del alambique, según lo que cada proyecto necesite, y que el maestro aprueba con su firma. Los agentes la siguen al pie de la letra; un cambio a la fórmula es una propuesta del agente que el maestro aprueba de nuevo.
- `.brewstillery/<alias>/` es el espacio de cada mantenedor, bajo su responsabilidad: su `fermento.md` y el material que quiera citar desde él. El fermento es una extensión del chat: el maestro escribe ahí sus propuestas extensas sin interrumpir la tarea que el agente tenga en curso, y el agente las contesta en el mismo archivo. No da autoridad por sí mismo. Es el único archivo que el sistema barre oficialmente al cerrar cada etapa de trabajo.
- `.brewstillery/skills/` guarda las skills que los maestros aprobaron para los agentes del proyecto; `AGENTS.md` indica leerlas de ahí. Las demás extensiones globales que aprobaron (6.38) se declaran en el settings del proyecto, sin credenciales ni datos de ningún equipo. Fabrewk genera desde el dominio los archivos con que cada herramienta las carga; nadie los edita a mano, y lo propio de un equipo nunca entra en ellos.
- `.brewstillery/<alias>/settings.toml` guarda sus preferencias personales; lo del proyecto vive en `.brewstillery/settings.toml`, para que un archivo personal nunca conceda autoridad sobre el proyecto.
- Fuera de todo repositorio, cada equipo tiene una carpeta privada de Fabrewk (6.51).
- `.brewstillery/data/` guarda el registro, del que derivan vistas como `STATUS.md` [decidido]. Los demás directorios que requiera producción, como el de evidencias, los nombra y organiza el diseño, y no se crean antes.
- Los alias usan minúsculas, dígitos y guion, y no pueden tomar los nombres reservados de `.brewstillery/` (como `data` o `bootstrap`).
- Solo el repositorio de Fabrewk tiene `.brewstillery/bootstrap/`, el registro provisional de su construcción a mano; al cerrarse el bootstrap se importa al registro único y queda de solo lectura, sin borrarse [decidido].
- Publicar o no `.brewstillery/` lo deciden los mantenedores de cada proyecto. Al instalarse, Fabrewk recomienda versionarlo en Git para mantener sincronizado el meta-harness; si deciden no publicarlo, muestra un aviso (6.27).
```

El punto 6.38, reemplazado completo:

```
**6.38. Seguridad, privacidad y extensiones controladas:** Se delimita qué puede leer, escribir, ejecutar o enviar a un proveedor cada agente, y se protegen credenciales, datos privados y fuentes restringidas. Se declaran los límites reales del aislamiento y de la autoridad humana, sin presentar instrucciones escritas como protección técnica demostrada. El aislamiento de cada agente lo da una pieza por sistema operativo, empezando por bubblewrap en Linux ARM64, con Docker como alternativa; un sistema cuenta como soportado solo cuando se prueba en él, y el aislamiento oculta a los agentes la carpeta privada del equipo (6.51). Evaluar cómo entra esto en la instalación (sección 1). Fabrewk aplica y comprueba el perfil de cada máquina; por ejemplo, la regla de este equipo: Codex se lanza dentro de un repositorio, nunca en `~/Dev`, porque su sandbox ve `.git`, `.codex`, `.agents` y `.aws` en el directorio de trabajo, y el 2026-10-04 dejó esas carpetas vacías en el disco. Las lecciones del equipo (6.51) se aplican así: como límites al lanzar cada tarea, que el agente conoce sin leer la carpeta privada [proyectado].

Extensión es todo lo que una herramienta de agentes carga además de su modelo: skills, servidores MCP, plugins, hooks, instalaciones directas como Playwright y cualquier otra. Las hay de dos alcances:

- **Globales, del proyecto.** Al incorporar un proyecto y en cada barrido, el agente analiza su alambique y su fórmula, busca las extensiones que le convienen (entre ellas, skills para cada agente según los lenguajes, herramientas y enfoque del proyecto, y para ahorrar trabajo repetido), evalúa sus permisos, procedencia, versiones y efectos, y se las propone al maestro. Solo las que el maestro aprueba se incorporan, fijas en la versión aprobada, y viajan a los remotos con el proyecto: un equipo que lo clona queda acoplado a ellas de inmediato, sin pasos manuales, en la herramienta que use, porque Fabrewk escribe para cada herramienta lo que esta exige para cargarlas (sección 2). Si una herramienta no admite alguna, Fabrewk lo dice; nunca salta las confirmaciones de seguridad que la herramienta pida por su cuenta, como confiar en una carpeta. El alambique de cada proyecto pide esa búsqueda desde su incorporación, como este la pide.
- **Del equipo.** Con las globales en marcha, el dueño de cada equipo decide si su plataforma se beneficia de otras propias. Esas son solo de ese equipo: no viajan, nunca amplían los permisos del proyecto ni cambian sus reglas. Fabrewk las detecta en las carpetas de usuario de cada herramienta y las muestra con la configuración efectiva (6.11); avisa cuando una lleva el nombre de una global o contradice las reglas del proyecto, y no las toca.

Lo que una extensión necesita para funcionar en un equipo (credenciales, tokens, rutas, versiones instaladas o límites de su hardware) nunca viaja con ella: la global declara qué necesita, cada equipo lo pone por su cuenta, en el almacén de la herramienta o en su carpeta privada (6.51), y Fabrewk dice qué le falta a ese equipo sin leer ni mostrar un secreto. Una extensión que mezcla el método con datos de un equipo se separa en esas dos partes: el método es global, y los datos quedan en el equipo, donde los límites de su hardware son lecciones (6.51). En este repositorio, `verify-part` y `codex-review` son las primeras: hoy fijan la memoria, los núcleos, las rutas y el toolchain de esta máquina.
```

El punto 6.51, reemplazado completo:

```
**6.51. Carpeta privada de cada equipo:** Fuera de todo repositorio, cada usuario de cada equipo tiene una carpeta privada de Fabrewk: `~/.config/fabrewk/` en Linux y la carpeta de configuración del usuario en macOS y Windows. Guarda lo que no debe viajar con ningún proyecto: las llaves y tokens del propio Fabrewk, como el de la central (6.50); lo que las extensiones necesitan en ese equipo cuando su herramienta no lo guarda (6.38), y los datos del equipo que la detección no encuentre. Las llaves van de preferencia en el almacén de llaves del sistema operativo y, si no, en un archivo con permisos solo para su dueño. Nunca concede autoridad sobre un proyecto ni amplía permisos; no copia las sesiones de Claude Code, Codex u otras herramientas, que guardan las suyas; nunca se copia entre equipos (6.46); el aislamiento la oculta a los agentes (6.38). Las preferencias de cada proyecto siguen en el espacio del mantenedor, para que un clon limpio las traiga; las comunes a todos los proyectos de un equipo quedan para después [decidido]. Guardará además la memoria de lecciones del equipo: lo que un agente pudo o no pudo hacer en él (por ejemplo, unas pruebas de mutación que agotaron la memoria), con su causa, el límite que lo evita y el perfil del equipo con que se observó, dentro de un tope de tamaño que fija la configuración. Fabrewk propone cada lección a partir de la evidencia y la persona la confirma en el chat activo; ningún agente la escribe por su cuenta. Una lección solo restringe (menos paralelismo, topes de memoria o de tiempo): nunca amplía permisos ni cambia criterios. Vale para todos los proyectos que Fabrewk sirva en ese equipo, y cada una cita el incidente que la originó, que queda en el registro del proyecto donde ocurrió. Tras los pilotos se evalúa si entra en el núcleo [proyectado].
```

Aprobarla pone este texto en el alambique en lugar de lo que reemplaza, y registra la decisión del maestro con sus palabras y su firma. Para aprobarla, un maestro corre el primero de estos comandos; para descartarla, el segundo. Cada uno le pide sus palabras.

    fabrewk approve p-f4fce84d
    fabrewk discard p-f4fce84d

### Skills que las herramientas cargan desde fuera del proyecto

Fabrewk solo lista sus nombres y no toca ninguna; conservarlas o quitarlas lo decide el dueño del equipo.

- claude: synced
- codex: ninguna
