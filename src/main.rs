const  ESTOESCONSTANTE :i8= 1;


fn main() {
    let resultado_factorial: u128 = calcular_factorial(25) ;
    println!("El resultado del factoriale es : {} ", resultado_factorial);
    let resultado_primo: bool = es_primo(17);
    println!("es primo: {} ", resultado_primo);
    inmutable();

    prueba_constante();
    shadowing();
    scalars();


 
}


fn calcular_factorial(number:u128)-> u128{
    if number == 0 || number == 1{
        1
    }else {
        let mut result: u128 = number ;
        for i in(1..number).rev() {
            result = result * i;
            
        }
        result
    }
}

fn es_primo(number:u128)-> bool {
    let mut es_primo:bool = true;
    let num: f64 = number as f64;
    if number > 1{
        for i in 2..((num.sqrt() as i128) + 1){
            if (number as i128) % i == 0{
               es_primo = false;
               break; 
            }
        }
    }
    es_primo
}

fn inmutable() {
    let mut x = 1;
    let mut z = 4;
    println!("el valor x es {}", x);
    println!("el valor z es {}", z);
    x = 2;
    z = 5;
    println!("el nuevo valor x es {} {}", x,z);
}

fn prueba_constante() {
    let mut  c:i8 = 1 ;
    print!("el valor de c es: {} ",c);
    while c < 100 {
        c = c + ESTOESCONSTANTE;
        print!("{} ", c)
    }
    
}

fn  shadowing() {
    let x = 1;
    let x = x + 23 ;
    let x  =  x -23/23;
    println!("el valor de x {} ", x)
}

fn scalars() {
    //enteros
    let ocho_bits:i8 = 1; //max positivo 127 negativo- 128
    let  diezsies_bits:i16 = 1;
    let  tresdos_bits:u32 = 1;
    let  siescuatro_bits:i64 = 1;
    let  unodosocho_bits:i128= 1;

    //float
    let float_tresdos:f32 = 2.65;
    let float_dato:f32 = float_tresdos + 23.54;

    //boolean
    let variable : bool = true;

    //character
    let my_char : char = 'a';

    
    
    let resultado = ocho_bits as f32 + float_tresdos;
    print!("valor total de es {} ", resultado)


    
}
