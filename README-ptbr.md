# Backend Builder

Ferramenta CLI para geração de projetos backend em Rust utilizando princípios de arquitetura limpa e uma interface de usuário de terminal.

## Descrição

O Backend Builder oferece uma TUI para configurar e gerar um template de API Rust. O projeto gerado é organizado nas camadas de domínio, aplicação e infraestrutura. A ferramenta utiliza um sistema de injeção baseado em marcadores para remover ou incluir blocos de código cirurgicamente com base na seleção do usuário, garantindo que o resultado seja sempre um projeto Rust válido e compilável.

## Requisitos

### Execução do construtor:
- Rust 1.82.0 ou superior.
- Cargo.

### Execução do projeto gerado:
- Diesel CLI (para migrações de banco de dados).
- Postgres ou SQLite.
- OpenSSL e pkg-config (em sistemas Linux).

## Instalação

Instale a ferramenta globalmente usando o Cargo:

```bash
cargo install --path .
```

Após a instalação, execute a ferramenta de qualquer diretório:

```bash
backend-builder
```

## Funcionalidades e Personalização

- Metadados do Projeto: Nome e descrição do diretório de saída.
- Banco de Dados: Seleção entre Postgres, SQLite ou Nenhum.
- Autenticação: Implementação opcional de JWT.
- Criptografia: Escolha entre Bcrypt ou Argon2 para hashing de senhas.
- Seleção de Domínio: Inclusão ou exclusão do domínio padrão de Usuário.
- Documentação: Integração opcional com Swagger/OpenAPI.

## Navegação

- TAB: Mover para o próximo campo.
- BACKTAB: Mover para o campo anterior.
- ENTER: Alternar seleção ou iniciar geração.
- BACKSPACE: Apagar caracteres em campos de texto.
- ESC: Sair da aplicação.

## Lógica de Geração

A ferramenta embute um template base utilizando a crate include_dir. Durante a geração, ela processa os arquivos fonte e remove blocos delimitados pelas tags @marker e @end caso a funcionalidade correspondente esteja desativada. Também modifica o arquivo Cargo.toml para incluir apenas as dependências necessárias.
