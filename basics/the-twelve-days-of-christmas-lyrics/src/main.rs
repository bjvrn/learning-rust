fn main() {
    let ordinals = ["first", "second", "third", "fourth", "fifth", "sixth", 
                                       "seventh", "eigth", "ninth", "tenth", "eleventh", "twelfth"];

    let phrases = ["A partridge in a pear tree", "Two turtle doves and", "Three french hens", 
                               "Four calling birds", "Five golden rings", "Six geese a-laying", 
                               "Seven swans a-swimming", "Eight maids a-milking", "Nine ladies dancing", 
                               "Ten lords a-leaping", "Eleven pipers piping", "Twelve drummers drumming"];

    println!("The Twelve Days of Christmas\n");

    for verse in 0..ordinals.len() {
        println!("[Verse {}]", verse + 1);
        println!("On the {} day of Christmas, my true love sent to me", ordinals[verse]);

        for phrase in (0..verse+1).rev() {
            println!("{}", phrases[phrase]);
        }

        println!("\n");
    }
}
