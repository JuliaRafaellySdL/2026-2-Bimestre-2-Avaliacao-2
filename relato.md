# Atividade 2.2 - Problema clássicos de concorrência

## Informações gerais

- **Professor**: [L. A. Minora](https://github.com/leonardo-minora/).
- **Integrantes**: [Julia Rafaelly Siqueira de Lima](https://github.com/JuliaRafaellySdL/), [Lidia Rebeka da Silva Fernandes](https://github.com/rebekafernandes-cyber/) e [Lyonara da Silva Camelo](https://github.com/Lyonara/).
- **Objetivo geral**: implementar solução em tecnologias diferentes os problemas clássicos de concorrência (jantar dos filósofos, produtor e consumidor, leitor e escritor, barbeiro)

---

# |:-------------------| 🦀 RUST 🦀 + 👾 Codex 👾 |-------------------:|

## ⚙️ Configuração do Docker:

<br>

```
FROM rust:1.85
WORKDIR /app
COPY bin/rust/produtor-consumidor.rs ./main.rs
RUN rustc main.rs -o programa
CMD ["./programa"]
```
<br>

---

## 🍽️ Jantar dos filósofos:
### Prompt usada:
Sou estudante iniciante de TADS, estou no 2º semestre e cursando Sistemas Operacionais. Estou aprendendo Rust e quero entender melhor a concorrência entre threads.

Explique o problema do jantar dos filósofos em rust, relacionando-o aos conceitos de Sistemas Operacionais. Use uma linguagem clara para iniciante e explique os termos importantes.

Quero que a resposta inclua:
- O enunciado do problema e o que representam os filósofos e os garfos.
- Quais problemas de concorrência podem ocorrer, especialmente deadlock e starvation.
- Um programa completo em Rust, com comentários, que eu possa salvar e executar.
- Uma explicação passo a passo da sintaxe Rust usada, incluindo threads, Mutex, Arc e join, se forem usados.
- Problemas que podem aparecer ao executar e como solucioná-los.
Use exemplos pequenos quando ajudarem a explicar. Ao final, resuma as ideias principais.

resposta do codex:
https://1drv.ms/o/c/db5b70ff1c6579c9/IgBzAhNvTesdRInU5OY5qUkZASvhXkhurxt7rYlqYKGMTO8?e=LMruT3
### Código:
```rust
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

const NUM_FILOSOFOS: usize = 5;

fn main() {
    // Cada garfo é um mutex: somente uma thread pode segurá-lo por vez.
    let garfos: Vec<Arc<Mutex<()>>> = (0..NUM_FILOSOFOS)
        .map(|_| Arc::new(Mutex::new(())))
        .collect();

    let mut threads = Vec::new();

    for filosofo in 0..NUM_FILOSOFOS {
        let garfo_esquerdo = Arc::clone(&garfos[filosofo]);
        let garfo_direito =
            Arc::clone(&garfos[(filosofo + 1) % NUM_FILOSOFOS]);

        let thread = thread::spawn(move || {
            for rodada in 1..=3 {
                println!("Filósofo {filosofo} está pensando.");
                thread::sleep(Duration::from_millis(100));

                // O último filósofo pega os garfos em ordem inversa.
                // Isso evita que todos formem um ciclo de espera.
                let (primeiro, segundo) = if filosofo == NUM_FILOSOFOS - 1 {
                    (&garfo_direito, &garfo_esquerdo)
                } else {
                    (&garfo_esquerdo, &garfo_direito)
                };

                let _primeiro_garfo = primeiro.lock().unwrap();
                let _segundo_garfo = segundo.lock().unwrap();

                println!("Filósofo {filosofo} está comendo (rodada {rodada}).");
                thread::sleep(Duration::from_millis(100));

                // Os mutexes são liberados automaticamente aqui,
                // quando os guardas saem de escopo.
            }

            println!("Filósofo {filosofo} terminou.");
        });

        threads.push(thread);
    }

    // Espera cada thread terminar.
    for thread in threads {
        thread.join().unwrap();
    }

    println!("O jantar terminou.");
}
```
### Saída:
<img width="649" height="284" alt="image" src="https://github.com/user-attachments/assets/2fd283b2-c3da-4cb8-a5f8-d60a2f48cbea" />

### Problemas:

---

## 💻 Produtor e Consumidor:
### Prompt usada:
Sou estudante de TADS e estou pagando sistemas Operacionais. 

Cursando 2° semestre 

Sou iniciante na área de tecnologia, ainda estou aprendendo Rust então explique o máximo de detalhes importantes para um bom aprendizado da linguagem. 

Gostaria de aprender mais sobre os principais problemas de concorrências de threads em Rust foque em detalhar, principalmente, produtor e consumidor. 

Quero que a resposta contenha códigos, explicações sobre o problema e a sintaxe da linguagem, de uma forma sucinta, e por fim descreva possíveis problemas e suas soluções.

resposta do codex:
https://1drv.ms/o/c/db5b70ff1c6579c9/IgBzAhNvTesdRInU5OY5qUkZASvhXkhurxt7rYlqYKGMTO8?e=LMruT3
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
