# SistemacRemote — Especificação

Fork de `rustdesk/rustdesk` (versão 1.5.5, commit `085b7a10a`) em
`sistemacsistemas/SistemacRemote`. Licença AGPL-3.0 (arquivo `LICENCE`).

Status: **rascunho para aprovação**. Nada no código foi alterado ainda.

## Princípio geral

Diff mínimo em relação ao RustDesk, para conseguir trazer as correções que eles
lançarem (`git fetch upstream && git merge upstream/master`) com poucos
conflitos:

* lógica nova fica em arquivos novos (`src/sistemac.rs`);
* nos arquivos existentes, só ganchos de uma linha, textos e imagens;
* **não** mexer no submódulo `libs/hbb_common` (ele aponta para
  `rustdesk/hbb_common`; alterá-lo exigiria um segundo fork);
* **não** renomear binários internos (`rustdesk.exe`, `librustdesk.dll`) na
  primeira fase — o nome que o usuário vê vem de `APP_NAME`, não do arquivo.

---

## 1. Servidor e chave embutidos

### Como o RustDesk resolve isso hoje

* O servidor padrão e a chave pública estão fixos em
  `libs/hbb_common/src/config.rs:116-117` (`RENDEZVOUS_SERVERS`, `RS_PUB_KEY`),
  dentro do submódulo.
* O mecanismo oficial de "cliente personalizado" (`custom.txt`, lido em
  `src/common.rs:2518` `load_custom_client`) exige um arquivo **assinado com a
  chave privada da RustDesk** (`src/common.rs:2621`, chave fixa `5Qbwsde...`).
  Ou seja, é o serviço pago deles; não serve para nós.

### Proposta

Novo módulo `src/sistemac.rs` com uma função `apply()` que, ao iniciar:

1. define `config::APP_NAME = "SistemacRemote"`;
2. preenche `config::OVERWRITE_SETTINGS` (valores travados, o usuário não
   consegue trocar) com:

   | chave                     | valor                          |
   |---------------------------|--------------------------------|
   | `custom-rendezvous-server`| `remote.sistemac.com.br` (a definir) |
   | `relay-server`            | `remote.sistemac.com.br` (a definir) |
   | `key`                     | conteúdo de `id_ed25519.pub` do servidor |
   | `api-server`              | vazio (não temos servidor Pro) |

3. os valores vêm de constantes no próprio módulo, com possibilidade de
   sobrescrever na compilação por variável de ambiente
   (`option_env!("SISTEMAC_RENDEZVOUS_SERVER")`, `option_env!("SISTEMAC_KEY")`),
   para gerar uma versão de teste apontando para outro servidor sem mudar
   código.

Gancho: **uma linha** no início de `load_custom_client()` em `src/common.rs`
(`crate::sistemac::apply();`). Essa função já é chamada em todos os pontos de
entrada — `core_main.rs`, `flutter_ffi.rs`, `service.rs` e
`platform/windows.rs` — então o serviço do Windows e a interface pegam o mesmo
valor.

A chave pública do servidor **não é segredo** (ela vai em todo cliente); pode
ficar no repositório público. A privada (`id_ed25519`) fica só no servidor.

### Efeitos colaterais de `APP_NAME != "RustDesk"` (a validar)

`is_custom_client()` (`src/common.rs:2718`) passa a ser verdadeiro. Isso já é
o comportamento de qualquer cliente personalizado do RustDesk, e traz:

* pasta de configuração passa a ser `%APPDATA%\SistemacRemote` e a pasta de
  instalação `C:\Program Files\SistemacRemote`;
* textos traduzidos que contêm "RustDesk" são trocados automaticamente pelo
  nome do app (`src/lang.rs:275`);
* verificação de atualização no site da RustDesk desligada
  (`src/common.rs:1069`) — bom, não queremos que ofereça o RustDesk oficial;
* alguns padrões mudam (`flutter/lib/common.dart:4067-4073`: tema "sistema",
  modo de aprovação "senha + clique", etc.) e alguns itens de menu somem
  (`desktop_home_page.dart:83`, `desktop_setting_page.dart:604`).

Esses 19 pontos (`grep -rn is_custom_client`) serão revisados um a um antes do
primeiro build de teste.

### Tela de servidor escondida (decidido)

`src/sistemac.rs` liga `hide-server-settings = Y` em `BUILTIN_SETTINGS`: some o
item "Servidor ID/Relay" da aba Rede. Proxy e WebSocket continuam visíveis
(clientes atrás de proxy corporativo precisam). Para voltar a mostrar, basta
remover essa linha e gerar novo build.

---

## 2. Servidor ID e relay

Sem fork: imagem oficial `rustdesk/rustdesk-server` (open source, AGPL),
rodando `hbbs` (ID/rendezvous) e `hbbr` (relay), só configurada.

**Decidido:** droplet novo na DigitalOcean, separado do SistemacWeb. Passo a
passo em [`docs/servidor/INSTALACAO.md`](servidor/INSTALACAO.md).

`docker-compose.yml` de referência (em `docs/servidor/`):

```yaml
services:
  hbbs:
    image: rustdesk/rustdesk-server:latest
    command: hbbs
    volumes: [ "./data:/root" ]
    network_mode: host
    depends_on: [ hbbr ]
    restart: unless-stopped
  hbbr:
    image: rustdesk/rustdesk-server:latest
    command: hbbr
    volumes: [ "./data:/root" ]
    network_mode: host
    restart: unless-stopped
```

Na primeira subida o `hbbs` gera `data/id_ed25519` e `data/id_ed25519.pub`. O
`.pub` é o que vai embutido no cliente. **Fazer backup do par de chaves**: se
for perdido, todos os clientes instalados param de conectar até receberem uma
versão nova.

Portas a liberar no firewall / roteador:

| porta | protocolo | serviço | uso |
|-------|-----------|---------|-----|
| 21115 | TCP | hbbs | teste de tipo de NAT |
| 21116 | TCP e **UDP** | hbbs | registro de ID e hole punching |
| 21117 | TCP | hbbr | relay (quando a conexão direta falha) |
| 21118 | TCP | hbbs | só se formos usar cliente web |
| 21119 | TCP | hbbr | só se formos usar cliente web |

Requisitos: uma VPS Linux pequena (1 vCPU / 1 GB atende dezenas de conexões;
o relay é o que consome banda), IP fixo e um nome DNS
(ex.: `remote.sistemac.com.br`). Usar o nome DNS no cliente, não o IP, para
poder trocar de servidor sem novo build.

---

## 3. Marca

### Nome

| Onde | Arquivo | Hoje | Novo |
|------|---------|------|------|
| Nome em tempo de execução | `src/sistemac.rs` (novo) | `RustDesk` | `SistemacRemote` |
| Propriedades do `.exe` (Flutter) | `flutter/windows/runner/Runner.rc:93-98` | `RustDesk`, `RustDesk Remote Desktop` | `SistemacRemote`, `SistemacRemote Acesso Remoto` |
| Propriedades da DLL | `Cargo.toml` `[package.metadata.winres]` | idem | idem |
| Nome do instalador | `build.py:897` | `rustdesk-{versão}-install.exe` | `sistemacremote-{versão}-install.exe` |

Nomes internos que **ficam** (fase 1): crate `rustdesk`, `rustdesk.exe`,
`librustdesk.dll`, pacote Flutter `flutter_hbb`. Trocar isso mexe em dezenas
de arquivos e no build; só vale se você fizer questão.

### Ícones e logo

**Fonte das imagens: pasta `imagens/`** na raiz do repositório (versionada no
git; o `.gitignore` do RustDesk ignora `*png`, por isso há uma exceção
`!imagens/**` lá). É a origem de todos os ícones e logos do app e também a
imagem do projeto (README, página do GitHub):

| Arquivo | Tamanho | Uso |
|---------|---------|-----|
| `imagens/logo.png` | 1254×1254, RGBA | ícone do app (`.ico`, bandeja, `icon.png`) |
| `imagens/Logo Tecnológico Sistemac Remote.png` | 2172×724 | banner: README, topo da tela inicial (`flutter/assets/logo.png`, máx. 300×60), instalador |

Observações:

* o ícone tem muitos detalhes e brilho; em 16×16 e 24×24 (bandeja, barra de
  tarefas) vai ficar borrado. Se possível, fazer uma versão simplificada
  (só o monitor com as setas, sem o halo) para os tamanhos pequenos;
* o fundo do banner é escuro e opaco: no tema claro do app ele aparece como um
  retângulo escuro. Ideal ter uma versão com fundo transparente.

Arquivos a substituir:

* `res/icon.ico`, `res/icon.png`, `res/32x32.png`, `res/64x64.png`,
  `res/128x128.png`, `res/128x128@2x.png`, `res/scalable.svg`, `res/logo.svg`
* `res/tray-icon.ico` (bandeja do Windows)
* `flutter/windows/runner/resources/app_icon.ico`
* `flutter/assets/icon.svg` (logo dentro do app)

Os `.ico` multi-tamanho (16/24/32/48/64/128/256) eu gero a partir do SVG.

### Cores

| Constante | Arquivo | Hoje |
|-----------|---------|------|
| `MyTheme.accent` (+ `accent50`, `accent80`) | `flutter/lib/common.dart:253-255` | `#0071FF` |
| `MyTheme.button` | `flutter/lib/common.dart:262` | `#2C8CFF` |
| Faixa da tela Sobre | `desktop_setting_page.dart:2681` | `#2C8CFF` |

Cores tiradas do logo (a confirmar com os valores exatos da marca):

* verde-limão (principal, "Remote"): aprox. `#9BE31E`
* azul-ciano (secundária, sinal Wi-Fi): aprox. `#2AA9F2`
* fundo azul-marinho: aprox. `#0B1626`

Aplicado:

| Constante | Novo valor | Motivo |
|-----------|------------|--------|
| `MyTheme.accent` (+50/80) | `#0077C8` | azul do logo escurecido: texto branco legível (contraste ~4,8:1) |
| `MyTheme.button` | `#1E90E0` | mesmo azul, tom de botão |
| Faixa da tela Sobre | `#0B1626` | fundo do logo |
| Slogan na faixa Sobre | `#9BE31E` | verde do logo; só sobre fundo escuro (em branco não dá leitura) |

### Ícones gerados

Gerados de `imagens/logo.png` (recortado até o desenho, sem o halo escuro):
`res/icon.ico`, `res/tray-icon.ico`, `res/icon.png`, `res/32x32.png`,
`res/64x64.png`, `res/128x128.png`, `res/128x128@2x.png`,
`flutter/windows/runner/resources/app_icon.ico`, e os arquivos opcionais de
cliente personalizado que o RustDesk já procura: `flutter/assets/icon.ico`
(atalhos), `flutter/assets/icon.png` (ícone no app e bandeja) e
`flutter/assets/logo.png` (banner 360×120 no topo da tela inicial).

Não trocados (fora do Windows): `res/mac-icon.png`, `res/mac-tray-*`,
`res/scalable.svg`, `res/logo.svg`, `flutter/assets/icon.svg`.

---

## 4. Licença (AGPL-3.0) e tela "Sobre"

O que a AGPL exige de nós, na prática:

1. **Manter** o arquivo `LICENCE` e os avisos de copyright do RustDesk.
2. **Disponibilizar o código-fonte** de exatamente a versão distribuída para
   quem recebe o programa — o repositório público no GitHub resolve, desde que
   cada versão publicada tenha uma tag (`v1.5.5-sistemac.1`, etc.).
3. Indicar que o programa foi **modificado**, e quando.
4. As nossas modificações também ficam AGPL (por isso o fork separado; o
   `SistemacWeb` não é afetado, porque não incorpora este código).

Além da licença, "RustDesk" é marca registrada: o nome e o logo deles não podem
aparecer como se fossem nossos — por isso a troca total da marca visível.

Mudanças na tela Sobre (`flutter/lib/desktop/pages/desktop_setting_page.dart`,
classe `_About`, ~linha 2640):

* link "Website" → site da Sistemac (hoje `https://rustdesk.com`);
* link "Declaração de privacidade" → página da Sistemac (hoje
  `https://rustdesk.com/privacy.html`);
* **novo** link "Código-fonte" →
  `https://github.com/sistemacsistemas/SistemacRemote`;
* texto de copyright, hoje `Copyright © <ano> Purslane Tech Pte. Ltd.`, passa a:

  ```
  Copyright © <ano> <razão social da Sistemac>
  Baseado no RustDesk, Copyright © Purslane Tech Pte. Ltd.
  Licenciado sob a GNU AGPL-3.0. Modificado pela Sistemac.
  ```

* `Cargo.toml` e `Runner.rc` (`LegalCopyright`): mesma ideia, em uma linha.

**Aplicado** (`desktop_setting_page.dart`, constantes `_kSistemac*` logo acima
de `class _About`):

| Item | Valor atual |
|------|-------------|
| Titular do copyright | `Sistemac Sistemas LTDA` |
| Link "Código-fonte (GNU AGPL-3.0)" | `https://github.com/sistemacsistemas/SistemacRemote` |
| Link "Website" | `https://www.sistemacsistemas.com.br` |
| Link "Declaração de privacidade" | vazio = escondido, até ter a URL (a do RustDesk fala do serviço deles, não do nosso) |
| Slogan | "Conexão remota segura e rápida" |

Metadados do executável (`Runner.rc`, `Cargo.toml`, `libs/portable/Cargo.toml`):
ProductName `SistemacRemote`, FileDescription `SistemacRemote - Acesso Remoto`,
CompanyName `Sistemac Sistemas`, LegalCopyright com Sistemac + RustDesk + AGPL.

Mantido de propósito: o "Powered by RustDesk" pequeno na tela inicial
(atribuição) e o arquivo `LICENCE`.

O equivalente no Android/iOS (`flutter/lib/mobile/pages/settings_page.dart`)
fica para quando formos gerar essas versões.

---

## 5. Build do instalador Windows

### Por que não compilar na sua máquina (pelo menos no início)

O build exige Rust, Flutter 3.24.5, LLVM 15, vcpkg num commit fixo (libvpx,
libyuv, opus, aom) e o `flutter_rust_bridge_codegen` numa versão fixa para
gerar a ponte Rust↔Dart (arquivos ignorados pelo git, gerados no CI). Montar
isso no Windows leva horas e quebra fácil.

### Proposta: GitHub Actions do próprio fork

O workflow `.github/workflows/flutter-build.yml` já gera o instalador Windows
x64 num runner `windows-2022`. Plano:

1. Novo workflow `sistemac-windows.yml` (arquivo novo, para não conflitar com
   os do RustDesk), disparado manualmente ou por tag `v*-sistemac.*`, que
   reaproveita o job Windows x64 do `flutter-build.yml` e publica o
   `sistemacremote-<versão>-install.exe` como artefato / release do GitHub.
2. Desligar nos Actions do fork os workflows do RustDesk que não usamos
   (nightly, F-Droid, macOS, Linux, Android), para não gastar minutos.
3. Repositório público → minutos de Actions gratuitos.

Saídas:

* `sistemacremote-<versão>-install.exe` — instalador/portátil (o mesmo exe
  roda sem instalar ou oferece "Instalar");
* `sistemacremote-<versão>-x64.msi` — gerado no mesmo workflow; instala como `C:\Program Files\SistemacRemote\SistemacRemote.exe`, aceita `msiexec /i ... /qn` para instalar sem perguntas em várias máquinas (GPO, Intune). A tela de licença do MSI usa `res/msi/sistemac/License.rtf` (aviso AGPL), no lugar do texto de privacidade da RustDesk.

**Assinatura de código:** sem certificado, o Windows SmartScreen mostra
"Editor desconhecido" na primeira execução. Um certificado de assinatura
(OV ~ R$ 1.500–3.000/ano) resolve; fica como etapa posterior.

---

## 6. Ordem de execução proposta

1. **Servidor** — subir hbbs/hbbr na VPS, abrir portas, guardar a chave. Testar
   com o RustDesk oficial apontado manualmente para ele.
2. **`src/sistemac.rs` + gancho** — servidor, chave e nome embutidos.
   Revisar os 19 pontos de `is_custom_client`.
3. **Workflow de build** — gerar o primeiro instalador de teste.
4. **Marca** — ícones, cores, textos do `.exe`.
5. **Tela Sobre / licença** — textos, links, tag da versão.
6. Teste ponta a ponta: duas máquinas, uma em rede diferente (força relay),
   instalar como serviço, reiniciar, reconectar.

Cada etapa vira um commit separado.

---

## 7. Integração com o Sistemac Orbit (proposta)

O Orbit é um site (web) onde os clientes abrem chamados de suporte. Não há
programa do Orbit instalado nas máquinas dos clientes.

### Fluxo

1. **Cliente abre o chamado já com o ID.** Botão novo "Abrir chamado" na
   tela inicial do SistemacRemote, que abre no navegador
   `https://<orbit>/chamados/novo?remote_id=<ID>`. O Orbit preenche o campo
   ID sozinho. (Sem o botão, o cliente digita o ID num campo do formulário.)
2. **Orbit guarda o ID** na ficha do cliente/equipamento, para os próximos
   chamados.
3. **Técnico clica em "Acessar"** no chamado. É um link
   `sistemacremote://connection/new/<ID>`; o navegador pergunta uma vez
   "Abrir SistemacRemote?" e o app conecta direto naquele ID.
4. **Cliente clica em "Aceitar"** na janela que aparece na máquina dele.
5. Opcional: o Orbit registra no chamado data/hora e técnico do acesso.

### Regras

* **Nunca** passar senha na URL (fica no histórico do navegador e em logs). O
  ID pode ir, a senha não.
* Senhas permanentes, se o Orbit guardar, ficam criptografadas e visíveis só
  para técnicos com permissão. Preferir "Aceitar" do cliente.
* O técnico precisa do SistemacRemote **instalado** (a instalação registra o
  protocolo `sistemacremote://`).
* Licença: Orbit e SistemacRemote só conversam por link/URL e linha de
  comando. O Orbit continua fechado; nenhum código do RustDesk vai para ele.

### O que muda em cada lado

| Lado | Mudança |
|------|---------|
| SistemacRemote | botão "Abrir chamado" (URL do Orbit embutida em `src/sistemac.rs`) — pequeno, fase posterior à marca |
| Orbit | campo `remote_id` no chamado e na ficha do cliente; aceitar `?remote_id=` no formulário; botão "Acessar" com o link `sistemacremote://` |

## 8. Decisões que dependem de você

1. **Endereço do servidor**: ~~qual VPS/provedor~~ droplet novo na
   DigitalOcean (decidido); **sem domínio**, cliente aponta para o Reserved
   IP `129.212.134.64` (decidido). Chave pública do servidor:
   `Lss7y8O+PDJNhSlqnlNTF2HpI+o+vzQlTQy9fftwqsQ=`.
2. **Logo e cores**: arquivo do logo (SVG de preferência) e as cores em hex.
3. ~~**Travar ou não as configurações de rede**~~ esconder a tela de servidor (decidido)
   (recomendado para clientes finais) ou só pré-preencher?
4. **Razão social e links**: nome jurídico para o copyright, URL do site e da
   política de privacidade.
5. **Build no GitHub Actions**: ok usar os Actions do fork público?
6. **Nomes internos**: tudo bem manter `rustdesk.exe` por dentro na fase 1?

---

## 9. Confirmação do acesso pelo cliente

### Como era (até o build nº 4)

O modo de aprovação não está definido, então vale "ambos": entra quem tem a
senha **ou** quem for aceito na janela da máquina remota.

* Técnico **com a senha**: entra direto. O cliente só recebe um aviso, que se
  minimiza em 3 segundos. Não há pergunta.
* Técnico **sem a senha**: a janela com "Aceitar" / "Cancelar" deve abrir no
  canto superior direito do cliente. O técnico vê o pedido de senha ao mesmo
  tempo, o que dá a impressão de que a senha é obrigatória.

### Decidido (23/12/2026)

Mesmo comportamento do AnyDesk:

| Máquina acessada | O que acontece |
|------------------|----------------|
| sem senha fixa | só entra se a pessoa clicar em "Aceitar" |
| com senha fixa, técnico digita a senha | entra direto, sem ninguém no PC |
| com senha fixa, técnico sem a senha | só entra se a pessoa clicar em "Aceitar" |

* Implementado em `src/sistemac.rs`: `verification-method =
  use-permanent-password`, via `DEFAULT_SETTINGS` (é padrão, não trava; pode
  ser mudado em Configurações → Segurança). O `approve-mode` fica sem valor,
  que já significa "senha ou clique".
* A senha de uso único deixa de valer. A tela inicial esconde esse campo e
  mostra "Informe este ID ao suporte e clique em Aceitar quando a janela
  aparecer." Se alguém reativar a senha de uso único nas configurações, o
  campo e o texto originais voltam.
* Senha fixa: Configurações → Segurança → "Configurar senha permanente". Forte
  e diferente em cada máquina. Para acesso sem ninguém, o programa precisa
  estar **instalado**.
* Sem mudança no protocolo: a decisão é da máquina acessada. Só as máquinas
  com a versão nova passam a exigir o clique.

### Pendente: janela que pode não ter aberto

No teste de 21/12/2026 (ID 493503005), duas tentativas sem login caíram após
13 s e 28 s com a conexão cortada pelo lado remoto, sem motivo. Clicar em
"Cancelar" envia um motivo; falha da janela de confirmação, ou o programa
sendo fechado, não. Nas máquinas sem senha fixa essa janela passa a ser a
única entrada, então a causa precisa ser confirmada **antes** de publicar, no log da
máquina acessada: `%APPDATA%\SistemacRemote\log\` (procurar
`Connection closed` e `connection manager`).
