[English](README.md)

# Fabrewk

Fabrewk es un meta-harness de código abierto para construir software con agentes de IA. Tú traes las ideas y decides;
los agentes hacen el trabajo, y Fabrewk mantiene separadas ambas cosas.

Los nombres vienen de una destilería. **Brewstillery** es la destilería del proyecto, la carpeta `.brewstillery/` de
su repositorio. Cada mantenedor escribe sus ideas en su **fermento**, una extensión del chat con los agentes. El
**alambique** destila lo que el proyecto debe ser, y la **fórmula** es la hoja de ruta que los agentes siguen al pie
de la letra; solo los maestros aprueban uno y otra, y cada decisión se firma con su llave SSH. El **registro** guarda
cada decisión y cada trabajo, para que cualquiera compruebe quién decidió qué. El ciclo: escribes o dices una idea, un
agente la redacta, un maestro la aprueba, los agentes la construyen dentro de la fórmula aprobada y el maestro audita
cada corte.

La versión **0.3.0** es una versión preliminar. Soporta únicamente **Linux en ARM64**. El modo de revisión aún no
está construido: Fabrewk puede mostrar un plan para él, pero no aplicarlo.

## Instalar

Necesitas `curl`, `ssh-keygen` de OpenSSH, `sha256sum`, `tar` y `gzip`. Descarga el script, léelo y luego ejecútalo;
estos comandos funcionan en fish y en una shell POSIX:

```sh
curl --proto '=https' --tlsv1.2 -fsSLO https://raw.githubusercontent.com/fabrewk/fabrewk/v0.3.0/install.sh
less install.sh
sh install.sh
```

O pásalo a `sh`:

```sh
curl --proto '=https' --tlsv1.2 -fsSL https://raw.githubusercontent.com/fabrewk/fabrewk/v0.3.0/install.sh | sh
```

El script verifica la firma de `SHA256SUMS` contra sus firmantes permitidos y luego la suma del paquete. Instala
un archivo, `~/.local/bin/fabrewk`, sin `sudo`, e indica cómo agregar su directorio a `PATH` si hace falta. Dentro
de un repositorio de Git con terminal, ofrece incorporarlo a Fabrewk: preguntas, un plan para leer y después tu sí
explícito y tus propias palabras antes de aplicar nada.

Confiar en el origen de la versión y en sus firmantes les da autoridad total sobre lo que el script instala.

## Que un agente tome la administración

Abre el chat de tu agente en la raíz de tu repositorio y dale este prompt:

```text
Instala Fabrewk desde https://raw.githubusercontent.com/fabrewk/fabrewk/v0.3.0/install.sh, leyendo el script completo antes de ejecutarlo con sh y sin pasarlo nunca por una tubería a una shell, y luego toma la administración de este repositorio con Fabrewk, siguiendo lo que te indique.
```

El agente te hace sus preguntas en el chat y te muestra el plan. Tú lo aplicas en tu propia terminal, con tus propias
palabras; desde entonces decides en el chat y los agentes llevan tus decisiones a Fabrewk, cada una firmada con tu
llave una vez que confirmas su uso.

### Firmantes de la versión

La versión la firma el maestro `xel`. Esta es la línea exacta de firmantes permitidos del script:

```ssh
xel namespaces="fabrewk-release" ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMpNfw3yY4sb7CO5xUCEfRQuPtw6UlYial7Y/MWCHFVf xel@fabrewk
```

Consulta cómo verificar una versión a mano en el [manual de instalación](docs/es-MX/installation.md#instalar-el-programa).

### Autocompletado y eliminación

Los archivos de autocompletado se quedan en el paquete; el script no los instala. Después de extraer
`fabrewk-0.3.0-linux-aarch64.tar.gz`, usa su directorio `fabrewk-0.3.0-linux-aarch64/completions/`:

- Copia `fabrewk.fish` a `~/.config/fish/completions/fabrewk.fish`.
- Copia `fabrewk.sh` a `~/.local/share/bash-completion/completions/fabrewk` para bash; para zsh, carga ese archivo
  con `source` después de `autoload -U bashcompinit; bashcompinit`.

Fabrewk no busca actualizaciones por su cuenta y no envía telemetría. Para quitar el programa, borra
`~/.local/bin/fabrewk`.

## Documentación

- [Instalación e incorporación](docs/es-MX/installation.md)
- [Trabajar con Fabrewk](docs/es-MX/working.md)
- [Comandos](docs/es-MX/commands.md)
- [Referencia de comandos generada](crates/fabrewk/doc/reference.es.md)

## Licencia y contribuciones

El código y la documentación de Fabrewk están bajo **MIT OR Apache-2.0**, a tu elección:
[LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE), [NOTICE](NOTICE). Las plantillas que Fabrewk escribe
en los repositorios que sirve están bajo MIT-0. La licencia no concede derechos sobre el nombre ni el logotipo
de Fabrewk.

El paquete de la versión incluye `THIRD-PARTY-NOTICES` y `THIRD-PARTY-NOTICES-std.html`, que cubren sus crates y
las bibliotecas enlazadas: la biblioteca estándar de Rust, musl libc y LLVM libunwind.

Todavía no se aceptan contribuciones externas. Cuando se abran, entrarán bajo la misma licencia con la que
salgan; entonces se decidirá si se pide un sign-off DCO.

Reporta las vulnerabilidades en privado mediante "Report a vulnerability" en la pestaña "Security" de
[github.com/fabrewk/fabrewk](https://github.com/fabrewk/fabrewk/security). No abras un issue público para reportar una
vulnerabilidad.
