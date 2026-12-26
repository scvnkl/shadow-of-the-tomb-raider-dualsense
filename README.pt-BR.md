# TombPad · Shadow of the Tomb Raider

[English](README.md) · [Русский](README.ru.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · **Português (Brasil)** · [Polski](README.pl.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md)

**[Baixar para Windows · TombPad-Windows.zip](https://github.com/scvnkl/shadow-of-the-tomb-raider-dualsense/releases/latest/download/TombPad-Windows.zip)**

O TombPad oferece suporte ao DualSense no Windows com ícones do PlayStation, vibração e gatilhos adaptativos. Ele lê o DualSense diretamente e apresenta um DualShock 4 virtual ao jogo. O início automático usa a **Epic Games**. A pasta do jogo permanece intacta.

## Primeira execução

1. Baixe **TombPad-Windows.zip**, clique com o botão direito e selecione **Extrair tudo**. Mantenha a DLL incluída ao lado de TombPad.exe.
2. Conecte o DualSense via Bluetooth ou USB. Feche outros programas de mapeamento de controles, como DS4Windows ou DSX.
3. Dê dois cliques em **TombPad.exe**. O programa se conecta ao jogo aberto ou o inicia pela Epic. Deixe a janela aberta. Se você usa outra loja, abra o jogo primeiro ou use `--wait` e inicie o jogo manualmente.

**Apenas na primeira execução.** Para usar todos os comandos, você precisa do driver [ViGEmBus](https://github.com/nefarius/ViGEmBus/releases/tag/v1.22.0). Se já estiver instalado, pule esta etapa. Se a conexão falhar, o TombPad oferece a opção de abrir a página oficial. O driver foi descontinuado e a instalação exige permissão de administrador. Se quiser usá-lo, baixe o instalador em **Assets**, execute-o, reinicie o computador se solicitado e abra o TombPad novamente. O driver não vem no pacote nem é instalado automaticamente.

## Gatilhos adaptativos

Segure **L2** para mirar. Solte **L1** e use o direcional para escolher o perfil de R2.

| ↑ Arco | ↓ Pistola | ← Escopeta | → Fuzil |
| --- | --- | --- | --- |
| Tensão crescente | Curso curto | Resistência forte | Pulsos |

Navegar nos menus também pode mudar o perfil. Ao voltar ao jogo, pressione a direção desejada novamente. Os efeitos acompanham seus comandos. O TombPad não detecta a munição, os acertos nem a arma equipada.

## Ajuda e desinstalação

- Se os comandos ficarem duplicados, feche outros programas de controle e desative a Entrada Steam para este jogo, se aplicável. Se o jogo já reconhecer o controle via USB, experimente **somente efeitos** sem o ViGEmBus.
- Abra o terminal na pasta extraída e execute `.\TombPad.exe --menu`. Escolha **2** para aguardar o jogo, **3** para testar os gatilhos, **4** para jogar sem resistência, **5** para usar somente os efeitos ou **6** para redefinir os gatilhos.
- Para desinstalar, saia com **Ctrl+C** e exclua a pasta do TombPad. Desinstale o ViGEmBus nas configurações do Windows somente se nenhum outro aplicativo o utilizar.

Utilitário não oficial para Windows, sem assinatura digital. Testado via Bluetooth com DualSense padrão, ViGEmBus 1.17.333.0 e Epic Definitive Edition 492.0_64. Outras lojas e a conexão USB não foram testadas. Não inclui arquivos do jogo.

[Compilar o código-fonte (em inglês)](README.md#build-from-source)
