use console::Term;
use rodio::{Decoder, OutputStreamBuilder};
use std::io::BufReader;
use std::fs::File;
fn main() {

    let stdout = Term::buffered_stdout();

    let stream_handle = OutputStreamBuilder::open_default_stream()
        .expect("open default audio stream");
    'game_loop: loop {
        //  println!( "inside loop");
        let file =  BufReader::new(File::open("/Users/agastyagaur/pd/keymoan/mech-keyboard-02-102918 (1).mp3").unwrap());
        let source = Decoder::new(file).expect( "Failed to decode audio file");

     

        let ch= stdout.read_char();


        match ch {
            Ok('a') => {

                stream_handle.mixer().add(source);
                println!("You pressed 'a'");
                
            
            },
            Ok('b') => {
               stream_handle.mixer().add(source);
               println!("You pressed 'b'");
            },
             Ok('c') => {
               stream_handle.mixer().add(source);
                println!("You pressed 'c'");
            },
             Ok('d') => {
               stream_handle.mixer().add(source);
               println!("You pressed 'd'");
            }, Ok('e') => {
               stream_handle.mixer().add(source);
               println!("You pressed 'e'");
            }, Ok('f') => {
               stream_handle.mixer().add(source);
               println!("You pressed 'f'");
            }, Ok('g') => {
               stream_handle.mixer().add(source);
               println!("You pressed 'g'");
            }, Ok('h') => {
               stream_handle.mixer().add(source);
               println!("You pressed 'h'");
            }, Ok('i') => {
               stream_handle.mixer().add(source);
               println!("You pressed 'i'");
            }, Ok('j') => {
               stream_handle.mixer().add(source);
               println!("You pressed 'j'");
            }, Ok('k') => {
               stream_handle.mixer().add(source);
                println!("You pressed 'k'");
            },
                Ok('l') => {
                stream_handle.mixer().add(source);
                println!("You pressed 'l'");
                }, Ok('m') => {
                stream_handle.mixer().add(source);
                println!("You pressed 'm'");
                }, Ok('n') => {
                stream_handle.mixer().add(source);
                println!("You pressed 'n'");
                }, Ok('o') => {
                stream_handle.mixer().add(source);
                println!("You pressed 'o'");
                }, Ok('p') => {
                stream_handle.mixer().add(source);
                println!("You pressed 'p'");
                }, Ok('q') => {
                stream_handle.mixer().add(source);
                println!("You pressed 'q'");
                }, Ok('r') => {
                stream_handle.mixer().add(source);
                println!("You pressed 'r'");
                }, Ok('s') => {
                stream_handle.mixer().add(source);
                println!("You pressed 's'");
                }, Ok('t') => {
                stream_handle.mixer().add(source);
                println!("You pressed 't'");
                }, Ok('u') => {
                stream_handle.mixer().add(source);
                println!("You pressed 'u'");
                }, Ok('v') => {
                stream_handle.mixer().add(source);
                println!("You pressed 'v'");
                }, Ok('w') => {
                stream_handle.mixer().add(source);
                println!("You pressed 'w'");
                }, Ok('x') => {
                stream_handle.mixer().add(source);
                println!("You pressed 'x'");
                }, Ok('y') => {
                stream_handle.mixer().add(source);
                println!("You pressed 'y'");
                }, Ok('z') => {
                stream_handle.mixer().add(source);
                println!("You pressed 'z'");
                },
            Ok('1') => {
                stream_handle.mixer().add(source);
             
            },
            Ok('2') => {
                stream_handle.mixer().add(source);
            
            },
            Ok('3') => {
                stream_handle.mixer().add(source);
                
            },
            Ok('4') => {
                stream_handle.mixer().add(source);
            },
            Ok('5') => {
                stream_handle.mixer().add(source);
            },          
            Ok('6') => {
                stream_handle.mixer().add(source);
            },
            Ok('7') => {
                stream_handle.mixer().add(source);
            },
            Ok('8') => {
                stream_handle.mixer().add(source);
            },
            Ok('9') => {
                stream_handle.mixer().add(source);
            },
            Ok('0') => {
                stream_handle.mixer().add(source);
            }
           
            _ => { 
                // Handle other characters or do nothing
            }
            
        }
          
    
    }
}
