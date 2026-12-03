fn main() {

    //iterera över listan
    //spara ner siffran som sågs
    //sk

    // om nästa siffra är densamma
    // räkna upp,
    // annars gå vidare.

    //när vi gått igenom listan så multiplicera dom 3 mest förkommande siffrorna.

    struct SeenNumber {
        number: u32,
        count: u32,
    }
    //skapa en array med structar som innehåller siffran och en counter
    let mut seen_numbers: Vec<SeenNumber> = Vec::new();

    let numbers = vec![
        7,
        57,
        55,
        57,
        76,
        78,
        57,
        45,
        43,
        78,
        43,
        76,
        43,
        78,
        57,
        45,
        57,
        76,
        43,
        43,
        76,
    ];

    for i in numbers {
        //Finns redan siffran?
        for y in seen_numbers {
            if i == y.number {
                //inkrementera count
                y.count+=1;
            }
            //Ser vi siffran för första gången, lägg till i listan av sedda nummer
            else {
                let seen_number = SeenNumber {
                    number: i,
                    count: 1
                };
                
                seen_numbers.push(seen_number);
            }
        }
        
    };

    //nu har vi en lista med alla unika siffror och deras count
    //dags att hitta dom 3 mest förekommande

    // let sorted_seen_numbers: Vec<SeenNumber>::new();

}