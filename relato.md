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
COPY bin/rust/arquivo.rs ./main.rs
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
### Comandos docker
```bash
docker build -t jantar-filosofos .
docker run -rm jantar-filosofos
``` 
### Saída:
<img width="257" height="476" alt="Captura de tela 2026-12-15 232512" src="https://github.com/user-attachments/assets/2d6b826e-0b2c-4d23-885f-1b3a74f0966f" />
<img width="286" height="370" alt="image" src="https://github.com/user-attachments/assets/3691e3eb-8e52-4280-827c-276d6fe43c5b" />

### Problemas:
1. **Deadlock (impasse):** pode acontecer se cada filósofo pegar um garfo e ficar esperando pelo outro. Como todos ficam esperando, ninguém consegue continuar. No código, o último filósofo pega os garfos em ordem inversa, quebrando o ciclo de espera e evitando esse impasse.
2. **Starvation (inanição):** um filósofo pode esperar por muito tempo enquanto os vizinhos conseguem pegar os garfos repetidamente antes dele. A mudança de ordem evita deadlock, mas não garante, por si só, que todos terão a mesma oportunidade de comer.
3. **Concorrência pelos garfos:** filósofos vizinhos compartilham um garfo e podem tentar usá-lo ao mesmo tempo. Cada garfo é protegido por um `Mutex`, que permite que apenas uma thread o segure por vez.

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
### Comandos docker
```bash
 docker build -t produtor-consumidor .
 docker run -rm produtor-consumidor
 ```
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
<img width="665" height="271" alt="image" src="https://github.com/user-attachments/assets/ccfd8b94-ed8a-4e8d-9f4e-af4fb25543a8" />


### Problemas:
1. problema para configurar a imagem do dockerfile
2. Memória cresce com itens acumulados
3. A ordem dos itens varia


## ✒️ Leitor e Escritor:
### Prompt usada:
Sou uma iniciante na área de programação cursando a disciplina de Sistemas Operacionais no curso de TADS

Assumindo o papel de profissional da área, explique sobre a resolução do problema clássico "Leitor e escritor", bem como implemente seu código na pasta rust, com base no uso do dockerfile de configuração presente no src para execução do código, replique o mesmo código no arquivo relato.md, preenchendo o tópicos referentes ao problema resolvido

### Código:
O mesmo código está em `src/bin/rust/leitor-escritor.rs` e pode ser salvo como `leitor-escritor.rs`:

```rust
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

// Estado compartilhado do recurso (por exemplo, um arquivo ou banco de dados).
struct Estado {
    leitores_ativos: usize,
    escritor_ativo: bool,
    escritores_esperando: usize,
}

fn main() {
    let recurso = Arc::new((
        Mutex::new(Estado {
            leitores_ativos: 0,
            escritor_ativo: false,
            escritores_esperando: 0,
        }),
        Condvar::new(),
    ));

    let mut threads = Vec::new();

    // Cria três leitores. Vários leitores podem acessar o recurso ao mesmo tempo.
    for id in 1..=3 {
        let recurso_compartilhado = Arc::clone(&recurso);
        threads.push(thread::spawn(move || {
            for rodada in 1..=2 {
                let (mutex, condvar) = &*recurso_compartilhado;
                let mut estado = mutex.lock().unwrap();

                // Espera se houver um escritor ativo ou esperando.
                // Essa regra dá preferência aos escritores e reduz sua starvation.
                while estado.escritor_ativo || estado.escritores_esperando > 0 {
                    estado = condvar.wait(estado).unwrap();
                }

                estado.leitores_ativos += 1;
                println!("Leitor {id} começou a ler (rodada {rodada}). Leitores ativos: {}", estado.leitores_ativos);
                drop(estado); // Não segura o mutex durante a leitura simulada.

                thread::sleep(Duration::from_millis(150));

                let mut estado = mutex.lock().unwrap();
                estado.leitores_ativos -= 1;
                println!("Leitor {id} terminou de ler. Leitores ativos: {}", estado.leitores_ativos);

                if estado.leitores_ativos == 0 {
                    // O último leitor avisa os escritores que o recurso está livre.
                    condvar.notify_all();
                }
            }
        }));
    }

    // Cria dois escritores. Apenas um escritor acessa o recurso de cada vez.
    for id in 1..=2 {
        let recurso_compartilhado = Arc::clone(&recurso);
        threads.push(thread::spawn(move || {
            for rodada in 1..=2 {
                let (mutex, condvar) = &*recurso_compartilhado;
                let mut estado = mutex.lock().unwrap();
                estado.escritores_esperando += 1;

                // Aguarda até que não haja leitores nem outro escritor ativo.
                while estado.escritor_ativo || estado.leitores_ativos > 0 {
                    estado = condvar.wait(estado).unwrap();
                }

                estado.escritores_esperando -= 1;
                estado.escritor_ativo = true;
                println!("Escritor {id} começou a escrever (rodada {rodada}).");
                drop(estado); // O mutex protege o estado, não toda a operação de escrita.

                thread::sleep(Duration::from_millis(250));

                let mut estado = mutex.lock().unwrap();
                estado.escritor_ativo = false;
                println!("Escritor {id} terminou de escrever.");
                condvar.notify_all();
            }
        }));
    }

    // Aguarda todas as threads para que o programa termine após as operações.
    for thread in threads {
        thread.join().unwrap();
    }

    println!("Simulação de leitores e escritores encerrada.");
}
```

### Como executar com Docker:
```bash
docker build -f src/dockerfile --build-arg ARQUIVO=leitor-escritor.rs -t leitores-escritores src
docker run --rm leitores-escritores
```

### Saída:
<img width="669" height="403" alt="image" src="https://github.com/user-attachments/assets/b4072e52-034c-46be-af0e-3a2cf5d344f3" />

### Problemas:
1. **Leitura simultânea com escrita:** poderia expor dados incompletos. O escritor espera a contagem de leitores chegar a zero, e leitores esperam enquanto um escritor está ativo.
2. **Dois escritores ao mesmo tempo:** poderia misturar alterações. O estado `escritor_ativo`, protegido pelo mutex, garante exclusividade.3. **Saída diferente em cada execução:** é esperado em concorrência; a ordem das mensagens não é fixa. O importante é que as regras de acesso sejam respeitadas.

---

## 💤 Barbeiro Dorminhoco:
### Prompt usada:
Sou estudante de TADS, estou no 2º semestre e cursando Sistemas Operacionais. Estou iniciando na área de tecnologia, aprendendo Rust e aplicando Docker no meu dia a dia de estudos, então explique com clareza e o máximo de detalhes importantes para um bom aprendizado resumindo as ideias principais.

Quero entender melhor a concorrência entre threads em Rust focando no problema clássico do Barbeiro Dorminhoco (1 cadeira de barbeiro, N cadeiras de espera, barbeiro dormindo quando não há clientes, cliente acordando o barbeiro ou indo embora se a sala de espera estiver cheia).

Explique o problema do Barbeiro Dorminhoco em Rust, relacionando-o aos conceitos de Sistemas Operacionais (como condições de corrida / race conditions, exclusão mútua, sincronização, bloqueio/espera e semáforos/variáveis de condição). Use uma linguagem acessível para iniciante e explique os termos importantes.

Quero que a resposta inclua:
1. O enunciado do problema, o que representam o barbeiro, os clientes, a cadeira de barbeiro e as cadeiras de espera, além dos cenários principais (barbearia vazia/barbeiro dormindo, barbeiro ocupado com vaga na espera e sala de espera cheia).
2. Quais problemas de concorrência e threads podem ocorrer nesse cenário (especialmente race conditions, deadlock, starvation ou perda de sinal/acordar incorreto) e como o Rust ajuda a prevenir vários deles em tempo de compilação.
3. Um programa completo e executável em Rust, bem comentado, simulando o barbeiro e os clientes com threads.
4. Uma explicação passo a passo da sintaxe Rust utilizada (threads, Arc, Mutex, Condvar ou canais/semáforos, join, etc.).
5. Como rodar o projeto com Docker (incluindo um exemplo de Dockerfile e os comandos docker build e docker run).
6. Problemas comuns que podem aparecer ao compilar ou executar o código e como solucioná-los, com pequenos exemplos quando ajudar. Ao final, resuma as ideias principais.

Entregue o código organizado, comentado e pronto para executar.
### Código:
### Saída:
### Problemas:
O problema demonstra a necessidade de sincronização entre processos ou threads que compartilham recursos limitados, evitando condições de corrida e garantindo a correta coordenação das operações.

---
