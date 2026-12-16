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
