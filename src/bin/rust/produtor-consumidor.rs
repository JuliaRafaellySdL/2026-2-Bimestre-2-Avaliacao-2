use std::sync::mpsc::sync_channel;
use std::thread;

fn main() {
    // Cria um canal para números i32, com espaço para 2 itens.
    let (tx, rx) = sync_channel::<i32>(2);

    let tx1 = tx.clone();
    let produtor1 = thread::spawn(move || {
        for numero in 1..=3 {
            println!("Produtor 1 envia {numero}");
            tx1.send(numero).unwrap();
        }
    });

    let tx2 = tx.clone();
    let produtor2 = thread::spawn(move || {
        for numero in 4..=6 {
            println!("Produtor 2 envia {numero}");
            tx2.send(numero).unwrap();
        }
    });

    // Descarta o transmissor original.
    drop(tx);

    let consumidor = thread::spawn(move || {
        // Recebe até todos os transmissores serem descartados
        // e a fila ficar vazia.
        while let Ok(item) = rx.recv() {
            println!("Consumidor recebeu {item}");
        }

        println!("Não há mais itens.");
    });

    produtor1.join().unwrap();
    produtor2.join().unwrap();
    consumidor.join().unwrap();
}
