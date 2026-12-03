# Mudanças

*Read this in [English](CHANGELOG.md).*

## 6.6.0 — 2026-12-03

- Aceitar e publicar links do GitHub em `serverUrls`.

## 6.5.0 — 2026-12-03

- Publicar múltiplos links de `guardian.json` nos metadados do servidor.

## 6.4.0 — 2026-12-03

- Publicar a classificação de acesso do servidor dedicado com base nas senhas dos grupos e na configuração legada de senha.

## 6.3.0 — 2026-12-03

- Enviar um histórico privado de `guardian.json`, `enshrouded_server.json` e `livemap.ini`. Preservar todas as configurações do Guardian e do Live Map, incluindo as chaves e os segredos do Live Map, e manter o filtro de credenciais do servidor de jogo.

## 6.2.0 — 2026-12-02

- Remover o atualizador automático, suas configurações padrão e seus arquivos de distribuição. Manter a consulta informativa de versões e a instalação manual.

## 6.1.0 — 2026-12-02

- Confirmar a identidade privada do servidor na inicialização e usar a credencial de sessão resultante para metadados, presença e fichas. Um HTTP 403 em qualquer envio interrompe toda a publicação até reiniciar o servidor.

## 6.0.0 — 2026-12-02

- Separar o `serverIngest` privado, usado na publicação, do `serverId` público, usado pela GUARDIAN SERVERLIST. Confirmar ou emitir os dois IDs na inicialização e gravá-los atomicamente em `guardian.json`.
- Exigir um receptor compatível com o novo protocolo. Ao atualizar um servidor que tem apenas o ID público legado, cadastrar um novo par e manter a entrada antiga no site.
- Enviar os SteamIDs das sessões acompanhadas quando o hook nativo de presença estiver indisponível.

## 5.2.3 — 2026-12-02

- Validar o ingest na inicialização. Um HTTP 403 posterior interrompe todos os envios até o reinício, registra o envio recusado no log do servidor e preserva as fichas pendentes localmente.

## 5.2.2 — 2026-12-02

- Confirmar o ID salvo na GUARDIAN SERVERLIST ao iniciar. Manter o ID reconhecido e gravar atomicamente o substituto de um ID desconhecido antes de publicar os dados do servidor.

## 5.2.1 — 2026-12-02

- Reutilizar o UUID do servidor em `guardian.json`. Solicitar um novo UUID apenas quando o campo estiver sem valor, com uma chave de idempotência nova compartilhada pelas retentativas daquele pedido.
- Validar e gravar atomicamente os IDs emitidos antes de publicar os dados do servidor.

## 5.2.0 — 2026-12-02

- Enviar os SteamIDs das conexões nativas ativas na amostra de presença da Guardian Server List quando a lista estiver completa.

## 5.1.1 — 2026-12-02

- Publicar XP, nível e habilidades quando o progresso do personagem é legível e a leitura do inventário falha.
- Validar fichas parciais com um teste automatizado de regressão.
- Publicar os pacotes versionados do Shroudtopia, a DLL avulsa, o atualizador, o manifesto de atualização e as somas SHA-256 pelo GitHub Actions.

## 5.1.0 — 2026-12-02

- Publicar estado, porta TCP e URL pública do Live Map. Consultar o log atual e depois PublicUrl em livemap.ini. Remover chaves de acesso e enviar URL nula quando indisponível.
- A GUARDIAN SERVERLIST adiciona o link do Live Map em Mods ativos, usa IP e porta do mapa quando necessário e posiciona Jogadores abaixo de Mods ativos.
- Validação: 53 testes Rust e 25 da GUARDIAN SERVERLIST aprovados. Release Windows compilada.

## 5.0.1 — 2026-12-02

- Cruzar eventos de ativação de mods Shroudtopia no Kiln com as versões registradas para informar a versão de mods ativos como o Live Map na GUARDIAN SERVERLIST.
- Validação: 52 testes Rust aprovados, incluindo recuperação da versão no formato de log do Kiln e exclusão de mods desativados. Release Windows compilada.

## 5.0.0 — 2026-12-02

- Salvar fichas somente em JSON e publicar o relatório do servidor com steamid e steamname. Preservar steam_id_64 e usar null quando o nome Steam for desconhecido. Encerrar a geração automática de fichas e assets HTML; arquivos antigos são preservados.
- Validação: 51 testes Rust e seis testes Node aprovados. Release Windows compilada. Sem teste de envio em produção.

## 4.1.1 — 2026-12-02

- Interromper os envios ao Cluster no startup atual se o pedido de ID falhar ou retornar um ID inválido. Registrar o motivo nos logs nativo do servidor e do Guardian. Preservar fichas locais para o próximo startup.
- Validação: 53 testes Rust aprovados, incluindo recusa de reutilizar um ID local após HTTP 403 ou resposta inválida. Release Windows compilada.

## 4.1.0 — 2026-12-02

- Separar a publicação em rotinas de segundo plano para metadados de startup, presença e ping médio a cada 15 segundos, e fichas JSON após salvar. Confirmar o ID do cluster a cada inicialização e enfileirar fichas em disco até a entrega. Incluir configuração sem senhas ou credenciais, versões do executável, mods observados e carregador.
- Validação: 53 testes Rust e 13 do Cluster aprovados. Release Windows compilada. Sem teste em jogo ou envio em produção.

## 4.0.0 — 2026-12-02

- Remover o proxy legado dbghelp e seu encaminhamento de crash dumps. Gerar diretamente guardian.dll como única biblioteca do Guardian, para Shroudtopia ou o plugin Shroudtopia do Kiln. Atualizar builds do GitHub e instruções de instalação.
- Validação: 52 testes Rust aprovados. Exports e metadados da release Windows confirmaram guardian.dll, CreateModInstance e a remoção de MiniDumpWriteDump. Sem teste dentro do jogo.

## 3.5.1 — 2026-12-01

- Incluir metadados do Windows em cada compilação da DLL, com versões de arquivo e produto do Cargo.toml, nomes de produto e interno, variante, responsável, direitos autorais, idioma e créditos. Validar metadados antes de gerar os pacotes do GitHub.
- Validação: 52 testes Rust aprovados. O Windows confirmou os campos do recurso na DLL Shroudtopia compilada.

## 3.5.0 — 2026-12-01

- Publicar contagens a cada 15 segundos e nas entradas ou saídas observadas, inclusive zero quando vazio. Executar envios em segundo plano e publicar fichas em JSON estruturado. Builds sem acesso às conexões ao vivo usam entradas aceitas e gravações finais.
- Validação: 52 testes Rust e 11 do receptor Cluster aprovados. Release Windows compilada. Eventos em jogo e migração PostgreSQL ainda não foram testados em execução.

## 3.4.2 — 2026-12-01

- Criar guardian.json quando ausente e preencher configurações faltantes com os padrões incluídos no startup e na migração offline. Preservar valores existentes e configurações legadas reconhecidas.
- Validação: 52 testes Rust e 4 de migração offline aprovados. Release Windows compilada.

## 3.4.1 — 2026-12-01

- Gravar o serverId emitido pelo Cluster na raiz do guardian.json, preservando as demais configurações. Migrar IDs emitidos nas versões anteriores antes de publicar.
- Validação: 51 testes Rust aprovados, incluindo migração e preservação das configurações. Release Windows compilada.

## 3.4.0 — 2026-12-01

- Ativar publicação no Cluster por padrão. Gerar e embutir um ingest por build e obter um UUID persistente do Cluster antes de enviar dados ou fichas. Reutilizar a chave de solicitação nas tentativas de emissão. Remover token e ID do modelo de configuração.
- Validação: 51 testes Rust e 9 do Cluster aprovados. Release Windows compilada. Emissão em produção ainda não testada.

## 3.3.0 — 2026-12-01

- Adicionar publicação opcional no Guardian Cluster com publication.enabled desativado por padrão. Publicar configurações selecionadas, builds, dados do carregador, contagens, endereços configurados e novas fichas HTML via HTTPS, com lotes limitados, registro de entregas e espera crescente nas falhas.
- Validação: 50 testes Rust e três testes do receptor do Cluster aprovados. Compilação release Windows concluída. Sem envio ao cluster em produção.

## 3.2.4 — 2026-12-01

- Aplicar atualização automática no startup sem anúncio no jogo nem contagem regressiva após confirmar hooks prontos. Preservar anúncios posteriores/manuais. Espelhar operações no log geral Guardian e no log nativo configurado; registrar tentativas em events.jsonl.
- Validação: testes Rust e compilação release aprovados; sem teste no jogo.

## 3.2.3 — 2026-12-01

- Informar os estados efetivos de Auto update e Auto download imediatamente abaixo de Mode no startup. Remover a linha anterior assíncrona; configuração inválida é informada como indisponível.
- Validação: 36 testes Rust existentes da biblioteca e 12 do atualizador aprovados; release compilada. Sem teste no jogo.

## 3.2.2 — 2026-12-01

- Renomear o executável companion para enshrouded_updater-guardian.exe na inicialização, nos pacotes GitHub e na documentação.
- Aplicar nova versão após a inicialização com download e reinício automáticos ativos, sem aguardar minimumUptimeSeconds na primeira passagem. Aguardar hooks prontos do processo e versão atuais; preservar anúncio, parada normal e rollback. Tentativas posteriores mantêm os prazos normais.
- Validação: 36 testes Rust da biblioteca e 12 do atualizador aprovados; prontidão rejeita processo/versão antigos e hooks indisponíveis. Release compilada. Sem teste no jogo.

## 3.2.1 — 2026-12-01

- Registrar no startup do servidor os estados do companion, download automático e reinício automático, inclusive quando o companion está desativado. Ações automáticas são informadas como desativadas com o companion desativado.
- Validação: compilação release e testes Rust existentes aprovados. Sem teste de startup dentro do jogo.

## 3.2.0 — 2026-12-01

- Adicionar atualizador Windows separado e oculto para Shroudtopia/Kiln, vinculado à identidade e ao ciclo de vida do servidor, com download configurável, anúncio nativo, parada normal, backup verificado, confirmação dos hooks e rollback. Download e reinício automáticos desativados por padrão; sem encerramento forçado.
- Validar manifesto estável oficial, build do servidor, versão mínima do companion, SHA-256 e exports Shroudtopia. Pacotes GitHub incluem atualizador e publicam manifesto. Saves, configurações e loaders preservados.
- Validação: 36 testes Rust da biblioteca e 11 do atualizador aprovados, incluindo padrões seguros, releases/exports e bloqueio de rollback com servidor ainda em execução. Compilação release aprovada. Processo Windows simulado confirmou execução oculta, bloqueio de duplicatas e saída sem reinício. Sem atualização real/teste no jogo ou execução em Wine/Proton.

## 3.1.3 — 2026-12-01

- Sincronizar o discriminador de aparência no resultado do leitor nativo após substituir o personagem, para que um personagem novo receba a cópia completa sem duplicar o cabeçalho S2BH. Preservar a referência diante de save de saída com cabeçalho duplicado; recusar entrada com referência duplicada ou falha de substituição.
- Validação: 32 testes Rust aprovados, incluindo troca do discriminador inicial/completo, preservação de resultados de erro e detecção de cabeçalhos duplicados. Disassembly do leitor e chamador confirma a inversão do resultado +8 em state+0x14c. DLL release compilada; sem confirmação desta correção dentro do jogo.

## 3.1.2 — 2026-12-01

- Suportar o build 6b0e847b (SizeOfImage 0x1dfd000). Validar o deslocamento ECS codificado no leitor de componentes e usar a flag verificada 0xe195c8 na leitura do nome, substituindo 0xe179c8 do build anterior. Preservar suporte ao build 6aeb143e, descoberta por patterns e bloqueio de layouts desconhecidos ou divergentes.
- Validação: 30 testes Rust, 5 testes Node, verificação offline do scanner/perfil contra o executável sincronizado 6b0e847b e metadados da DLL Shroudtopia aprovados. Inspeção estática dos acessos de conexão, singletons, chat e kick documentada em docs/COMPATIBILITY-6b0e847b.md. Sem teste dentro do jogo.

## 3.1.1 — 2026-11-24

- Na inicialização, marcar cópias persistidas como offline alterando meta.json final=0 antigo para final=1 antes de instalar os hooks. Preservar personagem, conhecimentos, datas do save e outros metadados. Saves periódicos de jogadores conectados voltam a indicar online normalmente; registrar falhas nos metadados.
- Validação: 28 testes Rust aprovados, incluindo reset de presença no reinício, preservação de metadados/datas e binários, metadados inválidos, idempotência e novo ciclo de save periódico/reinício. DLL release compilada; sem teste no jogo.

## 3.1.0 — 20/11/2026

- Fichas usam CSS, JavaScript, catálogos, arte e ícones compartilhados em guardian/assets/<versão>/. HTML mantém somente os dados do personagem e abre por file:// sem fetch.
- Assets gerados uma vez por versão na thread de saves; regeneração offline usa a mesma estrutura. Copiar a pasta assets junto das fichas. Fichas antigas incorporadas continuam válidas até serem regeneradas.
- Caminhos dos catálogos compatíveis com Live Map protegido por chave. Validação local: 27 testes Rust, 5 Node, 12 C++ do Live Map e teste HTTP isolado passaram (ficha, CSS, JS, imagens, chave, cache e bloqueio de travessia). Sem teste dentro do jogo.

## 3.0.9 — 20/11/2026

- Conflito guardian.json/guardiao.json resolvido por merge recursivo de chaves normalizadas. Valores do arquivo com última modificação mais antiga prevalecem (legado vence empate); listas ficam inteiras.
- Ambos os originais preservados separadamente antes de atualizar guardian.json e remover guardiao.json da pasta ativa. Backups anteriores da migração no mod não são sobrescritos. BOM UTF-8 aceito; JSON inválido/raiz não objeto mantém os originais intactos.
- Helper offline aplica as mesmas regras e não sobrescreve um backup de configuração com o outro. Validação automatizada local: 26 testes Rust e 4 testes Node passaram, cobrindo precedência, aliases, backups, idempotência e entradas inválidas. Sem teste dentro do jogo.

## 3.0.8 — 20/11/2026

- Build e Releases disponibilizam guardian-{versão}.zip (somente Guardian/Shroudtopia) e guardian-{versão}-full.zip (inclui runtime Visual C++ x64 local e aviso).
- Ambos validam listas de arquivos, hashes e manifestos independentes; SHA256SUMS.txt cobre os dois ZIPs e guardian.dll.
- Testes automatizados e validação dos pacotes pelo GitHub Actions; sem mudança de jogabilidade ou novo teste dentro do jogo.

## 3.0.7 — 20/11/2026

- Removidas DLLs do runtime Microsoft Visual C++ e seu aviso do ZIP. Mantidos somente arquivos do Guardian/Shroudtopia, configurações base, instruções, licenças e manifesto de hashes.
- Empacotamento valida lista explícita de arquivos permitidos, entradas e hashes do ZIP. Visual C++ Redistributable x64 documentado como pré-requisito separado do Shroudtopia.
- GitHub Actions executa testes automatizados e validação do pacote; sem mudança de jogabilidade ou novo teste dentro do jogo.

## 3.0.6 — 20/11/2026

- Artefato chamado guardian; o pacote completo usa o nome guardian-{versão}.zip. Pacotes gerados exclusivamente pelo GitHub Actions, mantidos como artefatos por 90 dias e publicados automaticamente em Releases para tags de versão correspondentes.
- Removidos instaladores obsoletos e caminhos pessoais do helper de build. Hashes do loader conferidos contra Shroudtopia oficial 0.1.1.

- GitHub Actions testa/compila somente Shroudtopia e gera guardian.dll, ZIP para a raiz do servidor e hashes SHA-256. Tags são conferidas contra Cargo.toml.
- ZIP inclui loader existente com hashes fixados, runtime Visual C++ local, configurações base, licenças e manifesto verificado. Procedência do loader documentada.
- Removido save de exemplo do template HTML incorporado.
- Testes automatizados locais e verificação dos hashes do ZIP; sem afirmar novo teste dentro do jogo ou execução pelo GitHub.

## 3.0.5 — 20/11/2026

- Relatório HTML renomeado para server_save.html. Ajustadas a geração, a ferramenta offline, a documentação e a migração de character.html/personagem.html.
- Testes automatizados de persistência e migração conferem o novo nome; sem mudança de jogabilidade.

## 3.0.4 — 20/11/2026

- Separadas a validação dos patterns principais e a compatibilidade dos recursos extras com layout fixo. Builds divergentes podem instalar os hooks principais se todos os patterns e verificações dos pontos de chamada forem aprovados.
- Divergência registrada no log nativo do servidor, guardian.log e console. Chat, leitura do nome e kick com offsets fixos ficam desativados em builds não verificadas.
- Travas nos callbacks impedem acessos do Guardian à memória quando os hooks estão desativados ou a instalação falha, mantendo as chamadas originais. Testes automatizados das travas; sem afirmar validação dentro do jogo em build divergente.

## 3.0.3 — 20/11/2026

- Verificação de atualizações, avisos de download, identificação no boot e link de suporte direcionados a edtereza/enshrouded-guardian, preservando os créditos originais.
- Respostas de releases lidas como JSON; rascunhos e pré-lançamentos ignorados. Ausência de release ou indisponibilidade da consulta registrada no log. Mantidos checkUpdates e os intervalos existentes.
- Teste automatizado do repositório, respostas e comparação de versões. Esta alteração não publica código nem cria releases no GitHub.

## 3.0.2 — 20/11/2026

- Modelos agrupados em templates/: save-viewer.html, guardian.example.json e initial-character/A.bin e K.bin. Referências de compilação, migração e documentação ajustadas sem alterar o conteúdo dos modelos.
- Recompilação e testes automatizados para conferir os novos caminhos; comportamento do jogo inalterado.

## 3.0.1 — 20/11/2026

- Corrigidos os textos em português ainda presentes em `src`, incluindo erros de busca dos ganchos. Removidas as traduções antigas e o seletor de tradução que já retornava apenas inglês.
- Módulos renomeados: access.rs, scan.rs, updates.rs, continuity.rs, state.rs, install.rs e logging.rs. Referências e imports atualizados; mantidos os anúncios de chat solicitados em português e os nomes antigos necessários à migração.
- Correção complementar da padronização em inglês da versão 3.0.0. Testes automatizados executados nesta entrega; sem nova validação com jogador conectado.

## 3.0.0 — 20/11/2026

- Nomes e esquemas de armazenamento em inglês: guardian.json, guardian.log, events.jsonl, heartbeat.json, client_save.json, server_save.json e character.html; pastas history, admin-history, original-first-join e rejected; marcador OUTDATED.
- Campos, eventos, decisões e mensagens técnicas passam a inglês. Configurações antigas e JSONs são migrados na inicialização; originais e logs históricos ficam preservados em legacy-backup, sem reescrever mensagens históricas como se fossem traduções verificadas. Saves binários e nomes dos jogadores não são traduzidos.
- Visualizador estático em inglês (save-viewer.html) e DLL Shroudtopia identificada como Guardian, instalada como guardian.dll. Anúncios do chat definidos pelo usuário continuam em português; logs técnicos registram o evento em inglês sem repetir seu texto.
- Atualização dos scripts e documentação. Alteração incompatível de caminhos/esquemas; migração preserva dados e recusa conflitos.

## 2.3.0 — 20/11/2026

- Whitelist usa `players` no lugar de `steamIds`; a chave antiga permanece como compatibilidade quando `players` não existe.
- Armazenamento passa a usar `guardian/`. Na inicialização, a pasta antiga é renomeada sem descartar arquivos; se ambas existirem, a ativação é interrompida para não sobrescrever cópias.
- Documentação, configuração de exemplo e scripts Windows atualizados. Teste automatizado de preservação dos dados na migração e recusa de conflitos; teste dentro do jogo pendente.

## 2.2.0 — 20/11/2026

- Quando a whitelist está desativada, cada conexão aceita registra SteamID64 e nome Steam no console, guardiao.log e no evento `conexao_sem_whitelist` de registro.jsonl, incluindo reconexões e administradores. Não adiciona IDs às listas.
- Nomes são lidos no evento nativo de entrada; nomes ilegíveis são identificados como indisponíveis e caracteres de controle são removidos. Captura depende do gancho no build suportado. Validação automatizada; conferência visual dentro do jogo ainda pendente.

## 2.1.0 — 20/11/2026

- Whitelist opcional por SteamID64 em `guardiao.json`, relida a cada entrada. Desativada por padrão; ativa, restringe todos os jogadores, inclusive admins e no modo observar. Falhas na configuração recusam novas entradas e registram o motivo.
- Lista `admins`: o personagem recebido substitui a referência do servidor, sem reset nem kick de primeira entrada. A cópia anterior é preservada em `admin-historico/`; falhas de gravação recusam a entrada e tentam restaurar os arquivos anteriores.
- Arquivo de exemplo e documentação das duas listas. Listas começam vazias, sem conceder privilégios automaticamente. Testes automatizados de regras de acesso e persistência/backup de admins; entrada real no jogo ainda precisa ser conferida.

## 2.0.0 — 18/11/2026

- **Mudança de comportamento:** contas sem cópia no servidor recebem um personagem reiniciado em nível 1 e XP zero, preservando a aparência, com inventários vazios, sem habilidades compradas e apenas a calça inicial. O personagem recebido é preservado antes da troca; falhas impedem a entrada e são registradas.
- Mensagens globais após o reset: aos 5 segundos do login, `[Guardião] {nome do personagem} acabou de vir de outro mundo.`; 1 segundo depois, `[Guardiao] Por isto, {nome do personagem} vai precisar sair e reconectar novamente.`; após mais 5 segundos, solicitação de kick sem banimento, aguardando o envio completo do save.
- Consulta do nome real do personagem, com rótulo genérico quando indisponível, e cancelamento de temporizadores de conexões reutilizadas. Esses ganchos dependem do build confirmado do servidor.
- **Mudança de comportamento:** uma cópia de build anterior pode voltar a ser restaurada; a conversão depende de o jogo conseguir carregá-la e salvá-la. Mantida a exceção para cópias anteriores a períodos sem o Guardião.
- Leitura dos dados do Save Editor, relatórios JSON de entrada e servidor e geração automática de `personagem.html` estático por conta Steam, com ícones e imagens incorporados, equipamentos, mochila, habilidades e conhecimentos.
- Integração com o loader Shroudtopia e anúncio global de primeira entrada.
- Esta versão consolida as alterações locais que ainda exibiam 1.1.0. Validação: 14 testes automatizados e carregamento em instância isolada; sequência completa de reset, anúncios e kick ainda requer conferência com jogador conectado.
- A partir desta entrega, cada nova alteração entregue incrementará a versão conforme SemVer; recompilações idênticas mantêm a versão.

## 1.1.0 — 04/11/2026

### Atualizações do jogo, sem perder progresso

- **Funciona na atualização do jogo de novembro de 2026 (build 1285601)** sem recompilar: os ganchos são
  achados por padrão de bytes, como em outubro.
- **Nunca faz um jogador voltar no tempo.** Se os ganchos não puderem ser instalados, o guardião avisa e marca
  todas as cópias como desatualizadas; quando ele voltar a funcionar, renova a cópia de cada jogador em vez de
  restaurar uma antiga.
- **Percebe quando o servidor rodou sem ele.** Ele grava um sinal de vida a cada minuto
  (`guardiao-dados/ativo.json`); se o mundo foi gravado muito depois do último (DLL removida, ganchos não
  achados), as cópias são marcadas do mesmo jeito.
- **Uma cópia de outra versão do jogo nunca é usada para trocar um personagem.** Cada cópia agora guarda o
  build do servidor que a gravou; na primeira entrada depois de uma atualização do jogo, o personagem atual fica
  e a cópia é renovada. As cópias da 1.0.0 não têm build, então a primeira entrada divergente de cada jogador
  depois de atualizar é aceita uma vez.
- **Histórico:** as 10 últimas cópias de cada jogador ficam em `historico/`, prontas para serem postas de volta
  à mão.

### Um guardião que aparece

- **Mensagens no console para tudo:** carregamento, modo, jogadores conectando, a decisão de cada entrada,
  cópias guardadas, avisos e erros — com o tamanho do personagem antes e depois quando algo difere.
- **Letreiro de inicialização** mostrado quando o mundo termina de carregar, para não se perder entre as linhas
  de boot do jogo. Os endereços dos ganchos vão só para o `guardiao.log`.
- **BisectHosting:** o painel mostra o `DLLMods/loader.log`, mas não a saída do servidor; agora o guardião
  também acrescenta as linhas dele lá. A instalação na BisectHosting (enviar para `DLLMods/`) está documentada.
- **Inglês por padrão**, português com `"idioma": "pt-BR"` (ou `"language"`) no `guardiao.json`, que também
  aceita `{"mode": "observe"}` além de `{"modo": "observar"}`.
- **Quando não consegue se ligar ao servidor,** diz claramente que está DESLIGADO, que nada é alterado e como
  avisar.

### Aviso de versão nova

- Consulta o GitHub ao ligar e depois a cada 24 horas. Quando há versão nova, um aviso emoldurado aparece no
  console e se repete a cada hora; as consultas param, porque o guardião já sabe.
- Nunca baixa nada nem envia nada sobre o seu servidor. Desliga com `"checkUpdates": false`. É o único acesso à
  rede do guardião.

## 1.0.0 — 24/10/2026

Primeira versão: o servidor dedicado guarda a sua própria cópia do personagem e do conhecimento de cada
jogador e a põe de volta quando alguém entra com outra, com o save recusado guardado como prova, modo
observar, troca conferida e ganchos achados por padrão de bytes.
