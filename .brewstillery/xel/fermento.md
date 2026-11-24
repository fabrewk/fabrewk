MAESTRO:

1. Extensiones globales y del equipo. Al analizar el alambique y la fórmula de un proyecto, los agentes me proponen qué extensiones del arnés le convienen como globales: skills, servidores MCP, plugins, hooks y cualquier otra que las herramientas carguen. Las que yo apruebe viajan a los remotos con el proyecto, para que un equipo que lo reciba se acople a ellas de inmediato, sin pasos manuales, en la herramienta que use. Después, cada equipo decide si su plataforma se beneficia de otras propias; esas son solo de ese equipo y no viajan. Lo que una extensión necesita para funcionar en un equipo, como credenciales, tokens, rutas o límites de su hardware, nunca viaja con ella: cada equipo lo pone por su cuenta. Las extensiones que hoy mezclan el método con datos de esta máquina se separan en esas dos partes.


AGENTE:

## Respuesta del integrador

**1. Extensiones globales, que viajan con el proyecto, y extensiones del equipo, que no viajan: lo que sigue a su aprobación en el alambique**

Tu idea ya está en el alambique: aprobaste como las redacté la estructura del repositorio, las extensiones controladas y la carpeta privada de cada equipo. Para construirla faltaban dos piezas, y van como propuestas. La regla R1 del proyecto, que hoy solo deja fuera del dominio AGENTS.md y CLAUDE.md, admite además los archivos con que cada herramienta carga las extensiones globales que apruebes, escritos por Fabrewk y nunca a mano, sin credenciales ni datos de ningún equipo. La fórmula gana una subfase propia, la 1g, que construye las extensiones globales y las del equipo y parte verify-part y codex-review: su método queda como skill global y los datos de esta máquina (memoria, núcleos, topes, rutas y toolchain) pasan a su carpeta privada, que Fabrewk lee para decirle al agente sus límites sin que el agente la abra. Ahí precisé dos cosas que el alambique deja al diseño: las skills globales siguen en su carpeta del dominio y las demás extensiones se declaran en el settings del proyecto; y, como ningún agente edita ese settings, la propuesta de una extensión se registra como una edición del alambique y aprobarla la escribe y la adopta en un solo movimiento tuyo. La subfase de los checks de Rust y los perfiles pasa a ser la 1h, y la versión 0.3.0 sale al cerrarla. Va una tercera propuesta que no nace de esta idea sino de la fórmula: la subfase en curso, el fermento como extensión del chat, abre con la edición del punto del alambique que fija las dos partes del fermento, para que sean los encabezados «Maestro [input]» y «Agente [output]» en vez de las líneas de hoy. Queda ligada a esta idea solo porque Fabrewk, hasta que esa subfase lo cambie, ata cada propuesta a un punto de tu fermento, y este es el único. Las tres se aprueban o se descartan por separado, desde el chat.

Destino: La regla R1 del proyecto y la fórmula, una propuesta cada una; la tercera, para el punto 6.7 del alambique, la pide la fórmula.

### Propuestas para un maestro

**Punto 1: una propuesta para las reglas del proyecto**

Lo que cambia:

La regla R1, con este texto:

```
**Domain of this repository.** Fabrewk's own code is the product and lives at the root, outside `.brewstillery/`: a Cargo workspace with one crate per ring under `crates/`, development tools under `tools/`, the licence files and a root `.gitignore` holding `/target` (D-041); and the product's own files, `install.sh`, `README.md`, `README.es-MX.md` and the manuals in `docs/en/` and `docs/es-MX/` (D-097). Besides these, only the files the tools require stand outside the domain: the entry files `AGENTS.md` and `CLAUDE.md` and, in the place each tool requires, the files with which it loads the global extensions a maestro approved (alambique section 2 and 6.38). Fabrewk writes those from the domain and no one edits them by hand; none holds a credential or a machine's data.
```

Aprobarla cambia las reglas del proyecto como se muestra, regenera RULES.md, y registra la decisión del maestro con sus palabras y su firma. Para aprobarla, un maestro corre el primero de estos comandos; para descartarla, el segundo. Cada uno le pide sus palabras.

    fabrewk approve p-971785db
    fabrewk discard p-971785db

**Punto 1: una propuesta para el alambique**

Lo que cambia:

El punto 6.7, reemplazado completo:

```
**6.7. Alambique y fermentos sin configuración incrustada:** Alambique y fermentos son Markdown libre, sin settings, frontmatter ni bloques de configuración que interfieran con su lectura. El fermento lo escriben y lo leen el maestro y el agente, cada uno solo en su parte: el maestro debajo del encabezado `## Maestro [input]` y el agente debajo del encabezado `## Agente [output]`, como los escribe el idioma de interacción del mantenedor (en inglés, `## Agent [output]`), cada uno solo en su línea y una sola vez fuera de los bloques de código, con instrucciones reducidas a lo indispensable. El mecanismo no confunde ejemplos o contenido Markdown con esos encabezados; si la separación es ambigua, se detiene sin sobrescribir nada. El alambique no tiene zona de respuestas (6.8).
```

Aprobarla pone este texto en el alambique en lugar de lo que reemplaza, y registra la decisión del maestro con sus palabras y su firma. Para aprobarla, un maestro corre el primero de estos comandos; para descartarla, el segundo. Cada uno le pide sus palabras.

    fabrewk approve p-f0d08c00
    fabrewk discard p-f0d08c00

### Skills que las herramientas cargan desde fuera del proyecto

Fabrewk solo lista sus nombres y no toca ninguna; conservarlas o quitarlas lo decide el dueño del equipo.

- claude: synced
- codex: ninguna
