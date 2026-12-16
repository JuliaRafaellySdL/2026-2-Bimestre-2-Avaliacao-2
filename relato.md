# Atividade 2.2 - Problema clássicos de concorrência

## Informações gerais

- **Professor**: [L. A. Minora](https://github.com/leonardo-minora/).
- **Integrantes**: [Julia Rafaelly Siqueira de Lima](https://github.com/JuliaRafaellySdL/), [Lidia Rebeka da Silva Fernandes](https://github.com/rebekafernandes-cyber/) e [Lyonara da Silva Camelo](https://github.com/Lyonara/).
- **Objetivo geral**: implementar solução em tecnologias diferentes os problemas clássicos de concorrência (jantar dos filósofos, produtor e consumidor, leitor e escritor, barbeiro)

---

# |:-------------------| 🦀 RUST 🦀 + 👾 Codex 👾 |-------------------:|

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
Sou estudante de TADS e estou pagando sistemas Operacionais. 

Cursando 2° semestre 

Sou iniciante na área de tecnologia, ainda estou aprendendo Rust então explique o máximo de detalhes importantes para um bom aprendizado da linguagem. 

Gostaria de aprender mais sobre os principais problemas de concorrências de threads em Rust foque em detalhar, principalmente, produtor e consumidor. 

Quero que a resposta contenha códigos, explicações sobre o problema e a sintaxe da linguagem, de uma forma sucinta, e por fim descreva possíveis problemas e suas soluções.
### Código:

```rust
use std::sync::mpsc::sync_channel;
use std::thread;
fn main() {
    // Canal com espaço para, no máximo, 2 itens aguardando.
    let (tx, rx) = sync_channel::<i32>(2);

    // Cada produtor recebe uma cópia do transmissor.
    let tx1 = tx.clone();
    let produtor1 = thread::spawn(move || {
        for numero in 1..=3 {
            println!("Produtor 1 enviando {numero}");
            tx1.send(numero).unwrap();
        }
    });

    let tx2 = tx.clone();
    let produtor2 = thread::spawn(move || {
        for numero in 4..=6 {
            println!("Produtor 2 enviando {numero}");
            tx2.send(numero).unwrap();
        }
    });

    // Fecha o transmissor original. O receptor só encerra
    // quando todos os transmissores forem descartados.
    drop(tx);

    let consumidor = thread::spawn(move || {
        // recv() espera um item. O while let termina quando
        // todos os transmissores forem descartados e a fila esvaziar.
        while let Ok(item) = rx.recv() {
            println!("Consumidor recebeu {item}");
        }

        println!("Todos os produtores terminaram.");
    });

    produtor1.join().unwrap();
    produtor2.join().unwrap();
    consumidor.join().unwrap();
}
```
### Saída:
<img width="600" height="265" alt="image" src="https://github.com/user-attachments/assets/243b78a5-a41b-435c-aa35-122c92803725" />

### Problemas:
1. problema para configurar a imagem do dockerfile
2. Memória cresce com itens acumulados
3. A ordem dos itens varia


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
