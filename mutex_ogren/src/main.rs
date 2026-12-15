use std::sync::Mutex;

fn main() {
    let sayac = Mutex::new(0);

    {
        let mut d = sayac.lock().unwrap();

        *d +=1;

        let d = sayac.lock().unwrap();

        println!("Sayac: {d}");
    }
}