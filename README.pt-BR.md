<p align="center">
  <img src=".github/banner.png" alt="Enshrouded Server Guardian protegendo os jogadores e seu progresso" width="100%">
</p>

<h1 align="center">Enshrouded Server Guardian</h1>

**Lista pública de servidores:** [guardian.coddafy.com](https://guardian.coddafy.com/)

> **Os créditos pela criação original do Enshrouded Server Guardian pertencem a Nicolas Ferreira.**
> Este projeto surgiu da recompilação e expansão do [projeto original dele](https://github.com/nicolasferreiraxn/Enshrouded-Server-Guardian)
> e só existe porque Nicolas o criou e compartilhou antes. Nosso trabalho consiste
> em expandir as funcionalidades e manter esta versão ampliada, sem reivindicar
> a autoria da criação original. Os avisos de copyright e a licença são preservados.

## Contribuições humanas e de IA

O desenvolvimento desta versão ampliada combina contribuições humanas e de IA: parte do código foi ajustada com auxílio de inteligência artificial e parte foi ajustada diretamente por um ser humano. Isso não altera os créditos pela criação original indicados acima.

<p align="center">
  <b>Progresso justo no seu servidor dedicado.</b><br>
  O servidor passa a ser a autoridade sobre o personagem de cada jogador — e não o PC de quem entra.
</p>

<p align="center">
  <a href="../../actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/edtereza/enshrouded-guardian/build.yml?style=for-the-badge&label=build" alt="Build"></a>
  <img src="https://img.shields.io/badge/Enshrouded-servidor%20dedicado-8b3fd1?style=for-the-badge" alt="Servidor dedicado">
  <img src="https://img.shields.io/badge/Rust-~700%20linhas-b7410e?style=for-the-badge&logo=rust" alt="Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/licença-MIT-3c9d5d?style=for-the-badge" alt="MIT"></a>
</p>

<p align="center">
  🇧🇷 Português · 🇺🇸 <a href="README.md">English</a>
</p>

---

> [!NOTE]
> **Atualização do jogo de novembro de 2026 (build 1285601): a v1.0.0 continua funcionando — não há nada para atualizar.**
> O guardião acha os ganchos por padrão de bytes, então sobreviveu a esta atualização do mesmo jeito que à anterior.
> Veja [Atualizações do jogo](#-atualizações-do-jogo) para saber o que acontece se uma atualização futura quebrar algo.

## 🔥 De onde veio

Quatro amigos num servidor dedicado. Dois problemas apareceram:

1. **Personagem de outro lugar.** O Enshrouded guarda o personagem no **cliente** e o envia ao entrar. Dava para
   jogar num mundo privado, se equipar lá e entrar no servidor compartilhado com aquele equipamento. Ou restaurar
   um backup local antigo e desfazer uma morte.
2. **Progresso acima do grupo.** Um jogador liberou receitas e itens de zonas muito à frente de onde o grupo
   estava. Limpar isso não adiantava enquanto qualquer um pudesse trazer de volta.

Os dois vêm da mesma raiz: **o cliente era a fonte de verdade do personagem**. O guardião inverte isso. O servidor
mantém a própria cópia do que gravou por último de cada jogador — e essa cópia vence.

## ✨ O que ele faz

| | |
|---|---|
| 🛡️ **Servidor manda** | na entrada, compara o personagem que chegou com a última cópia do servidor e, se divergirem, devolve a cópia do servidor |
| 🎒 **Nada vem de fora** | equipamento, nível, árvore de habilidades, inventário, descobertas e receitas valem o que o servidor viu |
| 🔍 **Prova de tudo** | guarda o save recusado **e** a cópia de referência daquele instante, para comparar sem conclusão errada |
| 👀 **Modo observar** | registra cada divergência sem mudar nada — para medir antes de impor |
| ✅ **Troca conferida** | depois de escrever, relê e compara; se não pegou, registra a falha em vez de fingir |
| 🔧 **Sobrevive a atualizações** | ganchos achados por padrão de bytes, não por endereço fixo |
| 🧩 **Combina com o Save Editor** | edite a cópia de um jogador, expulse ele, e ele volta com a sua versão |

## Lista pública de servidores

A GUARDIAN SERVERLIST está em [guardian.coddafy.com](https://guardian.coddafy.com/). A publicação vem habilitada por padrão. Para desativar, defina `publication.enabled` como `false` no `guardian.json` e reinicie o servidor.

Depois que o jogo inicia, o Guardian confirma com a GUARDIAN SERVERLIST o `serverIngest` privado de `guardian.json`. A API devolve esse ID e o `serverId` público associado ou emite um novo par se o identificador privado for desconhecido ou estiver ausente. O Guardian grava ambos antes de publicar. O site usa apenas o `serverId` público. O administrador da GUARDIAN SERVERLIST precisa aprovar o token de ingest de cada nova build. Se a confirmação ou gravação falhar, a publicação é suspensa naquela execução e as fichas ficam na fila local.

O Guardian verifica a identidade do servidor e a aprovação do ingest na inicialização. Os envios seguintes usam uma credencial de sessão mantida em memória. Qualquer HTTP 403 posterior, inclusive no envio de configuração, é registrado no log do servidor e interrompe os novos envios até o reinício.

Use `serverUrls` na raiz de `guardian.json` para publicar os links do servidor. Cada item contém `type` (`tiktok`, `facebook`, `instagram`, `discord`, `whatsapp` ou `github`) e `href` com uma URL HTTP ou HTTPS absoluta, sem usuário ou senha no endereço. É possível cadastrar mais de um link do mesmo tipo. Reinicie o servidor para publicar alterações nos links. Grave `[]` para limpar a lista publicada.

```json
{
  "serverUrls": [
    { "type": "discord", "href": "https://discord.gg/exemplo" },
    { "type": "github", "href": "https://github.com/exemplo/servidor" }
  ]
}
```

A API mantém um histórico privado de `guardian.json`, `livemap.ini` quando presente e `enshrouded_server.json` com credenciais filtradas. As chaves e os segredos do Live Map ficam na tabela privada do banco. [Detalhes da publicação](docs/CLUSTER.md)

| Envio em segundo plano | Frequência | Dados |
| --- | --- | --- |
| Dados do servidor | Uma vez por inicialização, depois de confirmar o ID | Configuração do jogo filtrada, versões, carregador, mods, endereços, capacidade, links e classificação de acesso. |
| Presença | A cada 15 segundos | Jogadores online, contas registradas, SteamIDs ativos quando identificáveis e ping médio. Servidor vazio envia zero jogadores. |
| Fichas | Após cada gravação da ficha no servidor | JSON com SteamID64, nome e data do save. As fichas aguardam em disco se a entrega falhar. |
| Histórico de configuração | Na inicialização e após mudanças detectadas em verificações a cada 5 segundos | Revisões privadas dos arquivos do Guardian, do jogo e do Live Map. |

O acesso fica **RESTRITO** quando todos os grupos exigem senha, **PUBLICO** quando nenhum exige e **PARCIAL** quando há grupos com e sem senha. A API recebe essa classificação sem receber as senhas do jogo. A whitelist do Guardian é independente dessa classificação.

Ao hospedar sua própria instância, atualize a API e aplique as migrações do banco antes de trocar a DLL. O guia detalha a sessão, os dados públicos e privados e o diagnóstico de publicação. [Documentação da publicação](docs/CLUSTER.md)

## 🚀 Instalação

1. Abra **[Releases](https://github.com/edtereza/enshrouded-guardian/releases/latest)**.
2. Baixe guardian-{versão}.zip, gerado exclusivamente pela build do GitHub.
3. Pare o servidor e faça backup das DLLs e configurações existentes.
4. Extraia o pacote ao lado de enshrouded_server.exe e restaure/mescle seus JSONs.
5. Inicie o servidor e confira guardian/guardian.log.

### Instalação com Kiln

Com o servidor parado, copie a DLL avulsa guardian.dll para mods/guardian.dll. A instalação do Kiln deve ter o plugin kiln/plugins/kiln-shroudtopia.dll. Em kiln/config/shroudtopia/shroudtopia.json, ou na configuração equivalente do perfil ativo, adicione o Guardian ao bloco mods com active igual a true. Use a DLL avulsa no Kiln, pois o ZIP do Shroudtopia também inclui o carregador próprio. Confira a ativação em kiln/logs/kiln.log.

Ao migrar de uma instalação antiga pelo proxy, faça backup e retire o proxy antigo do Guardian. Preserve guardian.json e a pasta guardian/.

### 🎚️ Escolhendo o modo

O guardião tem dois modos, escolhidos por um arquivo `guardian.json` na raiz do servidor, ao lado do
`enshrouded_server.exe`:

| modo | `guardian.json` | o que acontece quando um jogador entra com um personagem diferente da cópia do servidor |
|---|---|---|
| 🛡️ **Aplicar** (padrão) | `{ "mode": "enforce" }` | o Guardian aplica a cópia do servidor e guarda o save recusado |
| 👀 **Observar** | `{ "mode": "observe" }` | o Guardian registra a divergência em `guardian/events.jsonl` e preserva o progresso do jogador |

Para trocar: **pare** o servidor, edite ou crie o `guardian.json` e **suba** de novo. O modo só é lido no boot.
O `guardian/guardian.log` mostra qual modo está ativo (`Mode: ENFORCE` ou `Mode: OBSERVE`).

### Configuração completa

O Guardian cria `guardian.json` ao lado do executável e completa opções ausentes a partir do modelo. [Configuração de exemplo](templates/guardian.example.json)

| Campo | Padrão | Comportamento |
| --- | --- | --- |
| `mode` | `enforce` | Modo operacional carregado na inicialização. |
| `whitelist.enabled` | `false` | Ativa a lista de acesso. |
| `whitelist.players` | `[]` | SteamIDs permitidos, como texto. |
| `admins` | `[]` | SteamIDs, como texto, autorizados a atualizar a referência com o personagem recebido. A whitelist também se aplica a essas contas. |
| `serverUrls` | `[]` | Links públicos do servidor publicados na inicialização. |
| `publication.enabled` | `true` | Habilita a publicação na GUARDIAN SERVERLIST. |
| `publication.publicIps` | `[]` | Endereços IPv4 ou IPv6 públicos opcionais. |
| `publication.steamConnection` | `null` | Endpoint Steam opcional, como `{"ip":"198.51.100.11","port":15637}`. |
| `serverId` e `serverIngest` | Atribuídos pela API | UUID público e UUID privado. O Guardian os grava no cadastro. Preserve o par ao migrar o mesmo servidor. |

O atualizador automático foi removido. A consulta de versões continua informativa, e a troca da DLL é manual. Ao migrar de uma build que incluía o atualizador, o procedimento de atualização remove `enshrouded_updater-guardian.exe` da raiz com o servidor parado. O bloco legado `updates` é ignorado.

Quando o Steam ID ainda não tem um personagem guardado, o modo aplicar reinicia o personagem em **nível 1 e 0 XP**, sem habilidades compradas nem itens nos inventários e com apenas a calça inicial. A aparência é preservada. Antes da troca, A.bin, K.bin e os metadados recebidos são guardados em `guardian/<steam_id_64>/original-first-join/<data_hora>/`. Um personagem recém-criado que envia só a aparência segue a inicialização normal do jogo. Se a preparação, o backup ou a aplicação falhar, a entrada é recusada e o motivo vai ao log. O modo observar não reinicia personagens. A regra é por conta Steam, não por personagem individual.
Os arquivos e logs gerados são sempre em inglês, independentemente da configuração antiga de idioma. Os anúncios de chat definidos em português são preservados.

Um bom começo num servidor que já tem jogadores: rode em **observar** por algumas sessões, veja no `events.jsonl`
quem seria afetado e depois troque para **aplicar**. Há um arquivo de exemplo em
[`templates/guardian.example.json`](templates/guardian.example.json).

## 🔄 Atualizações do jogo

**Você não precisa atualizar o guardião a cada atualização do jogo.** Ele procura os ganchos por padrão de bytes toda
vez que o servidor sobe, então a mesma DLL continua funcionando enquanto o código do servidor que ela usa não mudar.

| build | data | v1.0.0 |
|---|---|---|
| 1273043 | outubro de 2026 | ✅ |
| 1285601 | novembro de 2026 | ✅ ganchos instalados, sem recompilar |

Depois de uma atualização do jogo, abra o `guardian/guardian.log` e veja o último boot:

- **`Ativo (ganchos instalados)`** — está ativo, nada a fazer.
- **`Não consegui instalar os ganchos ... O guardião está DESLIGADO`** — a atualização mexeu em algo de que o guardião depende.
  Ele **se recusa a remendar** e sai do caminho: o servidor roda exatamente como sem o mod, e **nenhum progresso se
  perde**. Os jogadores só ficam sem proteção até sair uma versão nova.

> ⚠️ **Se o guardião ficou desligado por um tempo** (a mensagem acima, ou você tirou a DLL) e os jogadores continuaram
> jogando, as cópias dele estão **mais antigas** que os personagens reais. Para atualizar as cópias com os personagens
> atuais, rode uma sessão no modo **observar** e deixe esses jogadores entrarem e salvarem.

Para ter mais tranquilidade na primeira sessão depois de qualquer atualização do jogo, você pode trocar para
**observar**, entrar uma vez, conferir que o `events.jsonl` diz `igual` para o seu personagem e voltar para **aplicar**.

## ⚙️ Como funciona

### Whitelist e administradores por Steam ID

> **Importante: outro personagem usando o mesmo SteamID64**
>
> A referência é por conta Steam, não por personagem. No modo `enforce`, se outro
> personagem da mesma conta entrar, o Guardião aplicará o save dessa conta
> armazenado no servidor e o enviará ao cliente. **O save local do personagem
> usado para entrar será sobrescrito com base na referência do servidor**,
> substituindo o progresso próprio dele. Para referências independentes, use
> contas Steam diferentes. Essa substituição não se aplica no modo `observe`
> nem a IDs em `admins`, cujo personagem recebido passa a ser a referência.
> Cópias marcadas como desatualizadas pela proteção de continuidade seguem a
> regra separada de renovação.

Em uma build divergente, os hooks principais só são instalados se todos os
patterns e verificações dos pontos de chamada forem aprovados. O aviso de build
divergente vai ao log nativo do servidor, guardian.log e console. Recursos extras
com layout fixo (chat, nome e kick) ficam desligados até a build ser verificada.

Na versão 3.0.0, use `guardian.json` e `mods/guardian.dll` (módulo `Guardian` no
Shroudtopia). Os logs são `guardian/guardian.log` e `guardian/events.jsonl`;
relatórios por conta: `client_save.json` e `server_save.json`.
A migração guarda os originais em `legacy-backup/`. O utilitário offline
`scripts/migrate-storage.cjs` também permite migrar os relatórios JSON com o
servidor parado, preservando uma cópia completa fora da pasta ativa.

Desde a versão 2.3.0, os arquivos ficam em `guardian/`. A pasta antiga
`guardiao-dados/` é migrada automaticamente se o destino não existir. Se ambas
existirem, o mod não é ativado até os dados serem conciliados, sem sobrescrever saves.
A chave antiga `steamIds` só é aceita quando `players` estiver ausente.

No `guardian.json` ao lado do executável, adicione `"whitelist": {"enabled": false, "players": []}` e `"admins": []`.
Use SteamID64 completos como textos nas listas (exemplo: `"76561199244298543"`).
Com `whitelist.enabled: true`, só os IDs de `whitelist.players` entram, inclusive
administradores. A whitelist vale também no modo observar. Desativada, não limita entradas.
Os IDs em `admins` aceitam o personagem recebido do cliente como referência, sem
reset inicial, substituição pela cópia antiga ou kick de reset. A cópia anterior
fica em `guardian/<steam_id_64>/admin-history/`; A.bin, K.bin e meta.json
passam a refletir o personagem que entrou. Isso não concede permissões nativas
de administração do jogo. As listas são relidas a cada entrada. JSON inválido ou
listas inválidas recusam novas entradas e registram o motivo; corrija o arquivo
para voltar a aceitar conexões. Veja `templates/guardian.example.json` para a estrutura.

Com a whitelist desativada, cada conexão aceita registra o SteamID64 e o nome
Steam do jogador em `guardian/guardian.log`, no console e no evento
`connection_without_whitelist` de `guardian/events.jsonl`. Reconexões também são
registradas. Isso não adiciona jogadores à whitelist nem à lista de administradores.
O nome é o da conta na conexão; não é o nome do personagem. A leitura usa o gancho
de conexão disponível no build suportado; nomes ilegíveis são marcados como indisponíveis.

Depois de reiniciar um personagem externo na primeira entrada, o Guardião agenda
duas mensagens globais de sistema pelo chat (sem exigir mod no cliente): aos
5 segundos do login, `[Guardião] {nome do personagem} acabou de vir de outro mundo.`;
1 segundo depois, `[Guardiao] Por isto, {nome do personagem} vai precisar sair e reconectar novamente.`
O nome é consultado na tabela de nomes de personagens do jogo; se ainda não
estiver disponível, aparece `O personagem`, sem confundir com o nome Steam.
Após mais 5 segundos solicita um kick nativo, sem banimento. A conexão é conferida
em cada etapa e uma reconexão não herda o temporizador antigo. O kick aguarda o
envio completo do save reiniciado; a sequência é cancelada se não puder terminar
em 40 segundos. A primeira entrada de um personagem já recém-criado não dispara
essa sequência. Os ganchos são habilitados apenas no build confirmado, com o
resultado e cada etapa registrados em `guardian/guardian.log`.

O Guardian grava fichas de personagem somente em JSON. O arquivo `guardian/<steam_id_64>/server_save.json` contém a ficha enviada à GUARDIAN SERVERLIST. Ele inclui `steamid` como texto e `steamname` com o nome Steam disponível ou `null`. O campo `steam_id_64` é mantido por compatibilidade. O relatório da entrada do cliente fica em `client_save.json`. HTMLs gerados por versões anteriores podem ser mantidos como histórico.

Para carregar pelo Shroudtopia, compile com `cargo build --release --target x86_64-pc-windows-msvc` e instale a DLL resultante como `mods/guardian.dll`. Em `shroudtopia.json`, adicione `"Guardian": { "active": true }` dentro de `mods`. Use uma instalação do Guardião por servidor. A desativação passa a valer após reiniciar o servidor.

<details>
<summary><b>Os ganchos</b></summary>
<br>

O Guardian é carregado pelo Shroudtopia ou pelo plugin do Kiln e instala os seguintes ganchos:

1. **Início de sessão** — o log que anuncia a entrada de um jogador, onde a Steam ID aparece e é amarrada à sessão.
2. **Leitura do save** — logo depois que o servidor lê o save de personagem que o cliente mandou.
3. **Escrita do save** — onde o servidor monta um save de personagem, que é como o guardião aprende a versão dele.

Os ganchos são achados **por padrão de bytes**. Foi assim que a DLL sobreviveu a uma atualização do servidor (build
1273043) sem recompilar. Se um padrão ficar ambíguo ou sumir, ela não instala aquele gancho em vez de remendar o
lugar errado.
</details>

<details>
<summary><b>As decisões a cada entrada</b></summary>
<br>

| decisão | significado |
|---|---|
| `primeira_entrada` | ainda não havia cópia; o que o cliente mandou vira a base |
| `progresso_inicial_recusado` | o modo aplicar recusou o primeiro personagem por nível ou XP inválido ou ilegível |
| `progresso_inicial_observado` | o modo observar registrou o progresso inicial inválido ou ilegível e permitiu a entrada |
| `igual` | bate byte a byte com a cópia guardada; nada a fazer |
| `substituido` | divergem; a cópia guardada é escrita no servidor e conferida |
| `divergente_observado` | divergem, mas o modo é observar, então só registra |

Se a escrita não pegar, ele registra `substituicao_falhou`.
</details>

<details>
<summary><b>O que ele guarda</b></summary>
<br>

Por jogador, em `guardian/<steamid>/`:

- `A.bin` — o personagem: nível, xp, árvore de habilidades, equipamento, inventário
- `K.bin` — o conhecimento: descobertas e receitas
- `meta.json` — versão, tamanhos e data da cópia
- `client_save.json` — dados da última entrada enviados pelo cliente, lidos com as validações do Save Editor
- `server_save.json` — dados da última cópia gerada pelo servidor, lidos com as mesmas validações
- `rejected/<carimbo>_substituido.bin` — o save que o cliente mandou e foi recusado
- `rejected/<carimbo>_referencia.bin` — a cópia que o servidor tinha naquele instante

E um `guardian/events.jsonl`, uma linha por evento.

Os relatórios JSON incluem nível, XP, habilidades, equipamentos, inventários principal e extra, nomes dos itens e conhecimentos. Os campos extras dos itens incluem durabilidade, nível, melhorias, aparência e engaste quando presentes. A seção `problemas` informa falhas de leitura e inconsistências detectadas pelo leitor. Blocos de aparência de personagens recém-criados são reconhecidos e ficam com nível e XP `null`, pois esses valores são inicializados pelo jogo. A leitura ocorre em uma fila limitada fora da thread do servidor.

O catálogo embarcado vem de `Save-Editor/data` e precisa acompanhar mudanças de IDs do jogo. A verificação do total de pontos depende de um valor que o editor solicita ao usuário. Os checksums do contêiner `.ksd` completo dependem desse contêiner, enquanto o Guardião recebe os blocos de personagem e conhecimento. Estes relatórios fazem leitura e diagnóstico.

A referência ao lado do recusado importa mais do que parece: sem ela, comparar uma recusa de horas atrás com a cópia
de agora mistura "o que o jogador trouxe" com "o que ele jogou depois".
</details>

## 🚫 O que ele não faz

- **Não é anti-cheat geral.** O que o jogador fizer na sessão é mantido — inclusive o que um trainer fizer enquanto
  ele está conectado.
- **Não toca no mundo:** construções, baús e tudo fora dos blocos de personagem e de conhecimento ficam como estão.
- **Acesso à rede:** a consulta de versões usa o GitHub e exibe avisos. As atualizações são instaladas manualmente com o servidor parado. A publicação na GUARDIAN SERVERLIST segue as regras da seção da lista pública.
- **Depende das entranhas do servidor.** Se uma atualização mover os padrões, os ganchos não se instalam e a DLL
  sai do caminho.

## 🛠️ Compilando

Os pacotes são gerados exclusivamente pelo **GitHub Actions**, com [log público](../../actions/workflows/build.yml), e disponibilizados em **Releases**.
A build testa e compila somente a versão Shroudtopia. Compilações locais são apenas para desenvolvimento/testes.

```powershell
cargo test --locked --target x86_64-pc-windows-msvc
cargo build --locked --release --target x86_64-pc-windows-msvc
```

## 🧩 Da mesma família

| | |
|---|---|
| 💾 **[Enshrouded Save Editor](https://github.com/nicolasferreiraxn/Enshrouded-Save-Editor)** | edite o personagem com uma interface que parece o jogo — e, com o guardião, as cópias do servidor |
| 🗺️ **[Enshrouded Interactive Map](https://github.com/nicolasferreiraxn/Enshrouded-Interactive-Map)** | mapa em tempo real no segundo monitor: sua posição, amigos e tudo o que já foi feito |

## ❤️ Créditos

- **Nicolas Ferreira** — criador original do [Enshrouded Server Guardian](https://github.com/nicolasferreiraxn/Enshrouded-Server-Guardian), base que tornou esta versão possível. Nossa contribuição é a recompilação e expansão das funcionalidades.

- Os formatos dos blocos de personagem e de conhecimento foram descobertos por medição; nada é copiado do código do jogo.
- **[kfc-parser / Enshrouded Mod Loader](https://github.com/Brabb3l/kfc-parser)**, do brabb3l — usado para ler os recursos do jogo.
- **BisectHosting** — o Jake e o Dylan entraram em contato, deixaram o guardião compatível com o carregador de DLLs deles e explicaram como instalar por lá. Obrigado por cuidarem da comunidade! 💜
- **Keen Games** — pelo Enshrouded.

---

<p align="center">
  <sub>
    Projeto de fã, sem vínculo com a Keen Games. Sem suporte oficial — use, leia, modifique e publique à vontade.<br>
    Código sob <a href="LICENSE">MIT</a>.
  </sub>
</p>

## Builds pelo GitHub e pacote completo

O GitHub Actions compila somente a versão Shroudtopia, executa os testes
automatizados e gera `guardian.dll`, `guardian-{versão}.zip`, `guardian-{versão}-full.zip`
e `SHA256SUMS.txt`. Executa em
push para main, pull requests e acionamento manual. Tags v<versão> devem coincidir
com Cargo.toml e publicam automaticamente em Releases os arquivos gerados pelo
GitHub após a build concluir com sucesso. O artefato guardian também fica
disponível no Actions por 90 dias.

Extraia guardian-<versão>.zip diretamente ao lado de
enshrouded_server.exe, com o servidor parado. Inclui mods/guardian.dll, loader
Shroudtopia, JSONs iniciais, instruções, licenças e
manifesto de hashes. Preserve backup das DLLs e configurações existentes; após
extrair, restaure/mescle seus JSONs. Não contém saves nem arquivos do jogo.

Os binários do loader foram conferidos por hash e são idênticos à release
oficial Shroudtopia 0.1.1. Seus hashes fixados e procedência estão documentados em
dependencies/shroudtopia/README.md. O GitHub compila o Guardian, não esse loader.

O empacotamento por scripts/package-shroudtopia.ps1 é restrito ao GitHub Actions.
A mesma build gera dois ZIPs. Escolha um:

- `guardian-{versão}.zip`: somente Guardian/Shroudtopia; instale o Visual C++ Redistributable x64 separadamente.
- `guardian-{versão}-full.zip`: os mesmos arquivos mais o runtime Visual C++ x64 local e seu aviso de licença.

Ambos são extraídos diretamente na raiz do servidor e possuem manifesto de
arquivos/hashes. `SHA256SUMS.txt` cobre os dois ZIPs e a DLL.
O verificador de atualizações consulta as versões estáveis publicadas em Releases.
Ao atualizar uma versão que incluía o atualizador, remova `enshrouded_updater-guardian.exe` da raiz com o servidor parado. As configurações antigas em `updates` são ignoradas.
Os testes automatizados não substituem validação dentro do jogo.


### Conflito entre arquivos de configuração

Se guardian.json e guardiao.json existirem juntos, os objetos serão mesclados
recursivamente. O arquivo com a data de última modificação mais antiga tem
prioridade nos campos repetidos; os campos ausentes vêm do outro arquivo.
Em empate, guardiao.json prevalece. Listas são preservadas inteiras, sem união.
Chaves antigas são convertidas antes do merge. Ambos os originais ficam em
guardian/legacy-backup/config/merge-<n>/ e somente guardian.json permanece ativo.
JSON inválido ou raiz que não seja objeto interrompe a migração sem alterar os
dois arquivos de configuração. O helper offline aplica as mesmas regras.


## Compatibilidade dos builds

O perfil atual suporta o build `6b0e847b` (imagem `0x1dfd000`, ECS `0xe195c0`) e mantém o build anterior `6aeb143e` (imagem `0x1dde000`, ECS `0xe179c0`). A leitura de nome usa a flag do mundo correspondente a cada perfil. Timestamp, tamanho da imagem e deslocamento ECS codificado no leitor de componentes precisam coincidir; chat e kick também exigem seus patterns exclusivos. Builds desconhecidos mantêm os recursos de layout fixo desativados. A validação offline não substitui o teste dentro do jogo.
