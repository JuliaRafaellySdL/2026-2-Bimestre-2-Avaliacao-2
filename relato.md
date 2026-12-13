# Atividade 2.2 - Problema clássicos de concorrência

## Informações gerais

- **Professor**: [L. A. Minora](https://github.com/leonardo-minora/).
- **Integrantes**: [Julia Rafaelly Siqueira de Lima](https://github.com/JuliaRafaellySdL/), [Lidia Rebeka da Silva Fernandes](https://github.com/rebekafernandes-cyber/) e [Lyonara da Silva Camelo](https://github.com/Lyonara/).
- **Objetivo geral**: implementar solução em tecnologias diferentes os problemas clássicos de concorrência (jantar dos filósofos, produtor e consumidor, leitor e escritor, barbeiro)

---

# |:-------------------| 🦀 RUST 🦀 + nome da IA escolhida |-------------------:|

## ⚙️ Configuração do Docker:

<br>

```dockerfile
FROM rust:1.85
WORKDIR /app
COPY Cargo.toml ./
COPY lib.rs ./lib.rs
COPY bin ./bin
RUN cargo build --release
ENTRYPOINT ["cargo", "run", "--release", "--bin"]
```
<br>

---

## 🍽️ Jantar dos filósofos:
### Prompt usada:
### Código:
### Saída:
### Problemas:

---

## 💻 Produtor e Consumidor:
### Prompt usada:
### Código:
### Saída:
### Problemas:

---

## ✒️ Leitor e Escritor:
### Prompt usada:
### Código:
### Saída:
### Problemas:

---

## 💤 Barbeiro Dorminhoco:
### Prompt usada:
### Código:
### Saída:
### Problemas:

---
