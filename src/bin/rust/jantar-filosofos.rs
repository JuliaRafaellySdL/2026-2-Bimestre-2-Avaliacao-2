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