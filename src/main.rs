fn main() {
    println!("Hello, world!");
}

#[test]
fn hello_test() {
    println!("hello didit");
}

#[test]
fn test_variable() {
    let name = "violet evergarden";
    println!("hello {}", name);
}

#[test]
fn test_mutable() {
    let mut name = "violet evergarden";
    println!("hello {}",name);

    name = "itachi uchiha";
    println!("hello {}",name);
}

#[test]
fn static_typing() {
    let name= "violet evegarden";
    println!("hello {}",name);

    //ini bakal error karna rust static typing string g bisa berubah ke int
    //name = 10;
    //println!("hello {}",name);
}


#[test]
fn shadowing() {
    //memakai nama yg sama pada variable yg berbeda tpi varibale yg pertama bakal tertutup
    let name = "violet evegarden";
    println!("hello {}", name);

    let name = 10;
    println!("hello {}", name);
}

#[test]
/* 2 data type in rust scalar & compound
scalar is single value = str, int, float , boolean,char
compound is multi value = tuple & aray */
// rust can auto detect datatype but we can explicit the data type with :
fn explicit() {
    let age: i32 = 20;
    println!("{}",age);
}

#[test]
//type number
fn number() {
    let a: i32 =20;
    println!("{}",a);

    let b: f64 = 10.5;
    println!("{}",b);
}

#[test]
//number conversion can use as
fn number_conversion() {
    let a: i8 = 10;
    println!("{}",a);

    let b: i16 = a as i16;
    println!("{}",b);

    let c: i32 = a as i32;
    println!("{}",c);
}

#[test]
//operation number
fn number_op() {
    let a = 12;
    let b = 8;
    let c = b * a;
    let d: f64 = a as f64 / b as f64;
    println!("{}",c);
    println!("{}",d);
}

#[test]
//augmentend assignmnet
fn augmentend_assignment() {
    let mut a = 10;
    println!("{}",a);

    a += 10;
    println!("{}",a);
}

#[test]
//boolean
fn boolean(){
    let a = true;
    let b:bool = false;
    println!("{}{}", a,b);
}

#[test]
//comparison operator
//hasilnya boolean
fn comparison_operator() {
    let result: bool = 10 > 20;
    println!("{}",result)
}

#[test]
//operasi boolean (&&=and,||=or,!=kebalikan)
fn op_boolean(){
    let absen = 70;
    let nilai_akhir = 80;

    let lulus = absen >= 75;
    let lulus_nilai = nilai_akhir >= 75;
    let lulus_final = lulus && lulus_nilai;
    println!("{}",lulus_final);
}

#[test]
//type data char pake petik 1
fn char() {
    let char1: char = 'a';
    let char2: char = 'b';

    println!("{} {}", char1, char2);
}


#[test]
//tuple
//saat println itu pke debugging information {:?}
fn tuple() {
    let data: (i32, f64, bool) = (10, 20.5, true);
    println!("{:?}",data);

    //akses data tuple bisa pake .
    // let a = data.0;
    // let b = data.1;
    // let c = data.2;

    // println!("{} {} {}", a, b, c)

    // destructing tuple = membongkar tuple dan simpan dlam variable
    // jika ada data yg g dibutuhkan pake _

    let (a, b, c) = data;
    println!("{} {} {}", a, b, c);
}

#[test]
//data tuple yg bisa diubah
fn mutable_tuple() {
    let mut data: (i32, f64, bool) = (10, 20.5, true);
    println!("{:?}",data);

    let (a, b, c) = data;
    println!("{} {} {}", a, b, c);

    data.0 = 20;
    data.1 = 30.4;
    data.2 = false;
    println!("{:?}", data);
}

//unit == tuple kosong
fn unit() {
    println!("hello");
}

#[test]
fn test_unit() {
    let result = unit();
    println!("{:?}",result)
}

//ARRAY = hnya satu data dan pke []
#[test]
fn array() {
    let array: [i32; 5]= [1,2,3,4,5];
    println!("{:?}",array);

    //mengakses array
    let a = array[0];
    let b = array[1];
    println!("{} {}", a,b)
}

#[test]
fn array_mutable() {
    let mut array: [i32; 5]= [1,2,3,4,5];
    println!("{:?}",array);

    let a = array[0];
    let b = array[1];
    println!("{} {}", a,b);

    array[0] = 10;
    array [1] = 50;
    println!("{:?}", array);

    //get panjang array
    let length: usize = array.len();
    println!("{}", length);
}

//two dimensional array
#[test]
fn dimensional_array() {
    let matrix: [[i32;2]; 2] = [
        [1,2],
        [3,4]
    ];

    println!("{:?}",matrix);
    println!("{}",matrix[0][0]);
    println!("{}",matrix[0][1]);
    println!("{}",matrix[1][0]);
    println!("{}",matrix[1][1]);
}

//constant =variable immutable use const
// const vs let itu const tidak memiliki mutable dan nama const biasanya hruf besar
const MAXIMUM: i32 = 100;

#[test]
fn constant () {
    const MINIMUM:i32 = 0;
    println!("[{} {}]",MINIMUM,MAXIMUM);
}

#[test]
//variable scope itu dmana varibale bisa digunakan
fn variable_scope (){
    let a = 1;  //variable scope

    {// innner scope
        println!("inner scope a: {}", a);
        let b = 2;
        println!("inner scope b: {}", b);
    }

    println!("outer scope a: {}", a);
    // println!("outer scope b: {}", b); // b hanya tersedia di blok dalam
}

/* memori management in rust
Rust membagai data memori jadi 2 yaitu stack and heap
stack bgian dmana data disimpan dalam structur tumpukan, last in first out, semua datanya fixed size
Heap,dmana untuk menyimpan data di heap akan melakukan request ke heap,lalu didalammnya memory allocator bertugas mencari ruangan yg kosong.setalah itu akan di beri pointer(petunjuk) kmna lokasi data di heap
pointer ini berukuran fixed size dan disimpan di stack */

#[test]
fn stack_heap () {
    function_a ();
    function_b ();
}

fn function_a(){
    let a = 10;
    let b = String :: from ("messi");

    println!("{}, {}",a, b)
}

fn function_b(){
    let a = 20;
    let b = String :: from ("ronaldo");

    println!("{}, {}",a, b)
}

//string and &str(string slice)
// &str itu string yg fixed jdi bisa disimpan distack sedangkan string bisa mengembang disimpan di heap
// karna &str itu fixed size maka opearasi &str immutable isi datanya g bisa diubah
//ketika dibuat variable mutable dan mengubah isi data &str yg sbnearnya terjadinya mengganti isi varibale bukan mngubah isi dri &str
//&str
#[test]
fn string(){
    let name: &str = " didit eko setyo ";
    let trim: &str = name.trim();

    println!("{}",trim);
    println!("{}",name);

    let mut username: &str ="vio";
    println!("{}", username);
    username ="budi";// ini yg berubah bukan string slicenya tapi variablenya sehingga data vio msh tetap ada di memory stack
    println!("{}",username); 
}

//string
#[test]
fn string_type() {
    let mut name: String =String::from("viole");
    name.push_str(" evegarden");
    println!("{}",name);

    // name.replace("viole","naruto");
    // println!("{}",name); //repalce ini membuat hasil baru buakn mngagnti value stringnya jdi kalo kita tidak bikin variable baru hasilnya tetap viole evergaraden

    let name2 = name.replace("viole","naruto");
    println!("{}",name2);// baru berubah

}

//ownership = digunakan rust mengelola data dimemoru tanpa harusnya ada fitur garbage collection
//aturan di ownership :-setiap value dirust harus punya owner -dalam satu waktu hanya oleh ada satu owner - ketika owner keluar scope maka value akan di hapus
#[test]
fn ownership_rules() {
    // a tidak bisa diakses disni,blum dideklarasikan
    let a = 10; // a bisa diakses mulai dri sini
    {// b tidak bisa diakses blum dideklarasikan
        let b =20;
        println!("{}",b);
    }//scope b selesai, b dihapus, b tidak bisa diakses lgi

    println!("{}",a)
}//scope selesai,a dihapus, a tidak bisa di akses lgi

/* data copy
sesuai dgn ownership rules, setipa value hrus dimiliki satu owner pada satu waktu.
semua data bersifat fixed size dan disimpan di stack, ketika ditambhakan variabel baru(owner baru) maka data akan dicopy dri variable lama
maka dri itu tiap data akan selalu memiliki satau owner*/
#[test]
fn data_copy() {
    let a = 10;
    let b = a; //maka data a dri copy ke b

    println!("{} {}",a, b);
}

/* ownership movement
data copy itu tida berlaku untuk tipe data yg disimpan di heap
sperti aturan ownership dalam satu value hanya dimiliki satu owner
maka ketika kita buat variable baru(ownwer baru) dari variable lama(owner lama maka yg terjadi bukanlah copy tpi trasnfer ownership lama ke baru)
setelah tf selesai owner lama tidak lgi dianggap valid digunakan*/
#[test]
fn ownership_movement(){
    let name1 = String::from("dett");

    //ownership dri name 1 dipindahkan ke name 2
    let name2 = name1;
    // name 1 itu g bisa diakses lgi siini

    println!("{}",name2 );
}

/* CLONE
lalu bgaimana cara kita copy data di heap ??? yak pake clone
saat kita memanggil clone() maka method akan mengcopy data string menjadi data string baru
semua tipe data yg dismpan di heap di rust memiliki methode clone() */
#[test]
fn clone () {
    let name1 = String::from("dett");
    let name2 = name1.clone();

    println!("{}", name2);
}

//IF Expression
#[test]
fn if_expression () {
    let value = 9;

    let result = if value >= 8 {
        "good"
    } else if value >= 6 {
        "not bad"
    } else {
        "bad"
    };

    println!("result: {}", result)
}

#[test]
// latihan sentiment
/*0.0..=1.0	Rentang 0.0 sampai 1.0, inklusif
.contains(&score)	Memeriksa apakah score berada dalam rentang
!	Membalik nilai boolean*/
fn sentiment_analysis () {
    let score: f64 = 0.85;
    
    let sentiment = if !(0.0..=1.0).contains(&score) { 
        "Invalid score"
    } else if score >= 0.80 {
        "Very Positive"
    } else if score >= 0.60 {
        "Positive"
    } else if score >= 0.40 {
        "Neutral"
    } else if score >= 0.20 {
        "Negative"
    } else {
        "Very Negative"
    };
    println!("Sentiment: {}", sentiment);

}

#[test]
//Looping
fn loop_expression () {
    let mut counter =0;

    loop {
        counter += 1;

        if counter >= 10{
            break;
        } else if counter % 2 == 0 {
            continue;
        }

        println!("counter : {}", counter);
    }
}

#[test]
//return value loop
fn loop_return_value () {
    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter > 10 {
            break counter *2;
        }
    };

    println!("counter : {}",result)
}

#[test]
//loop label untuk memberi nama pd loop sehingga bisa memilih loop mana yg di hentikan
fn loop_label () {
    let mut number =1;
    'outer:loop {
        let mut i = 1;
        loop{
            if number > 10 {
                break 'outer;
            }

            println! ("{} x {} = {}", number, i, number * i);
            
            i +=1;
            if i >10{
                break;
            }
        }

        number +=1;
    }
}

#[test]
//while loop = perulangan dgn kondisi 
fn while_loop () {
    let mut counter = 0;
    while counter <= 10 {
        if counter % 2 == 0 {
            println!("counter : {}", counter);
        }
        counter += 1;
    }


}

#[test]
fn array_itteration () {
    let array: [&str; 5] = ["A","B","C","D","E"];
    let mut index = 0;

    while index < array.len() {
        println!("value: {}",array[index]);
        index +=1;
    }
}

#[test]
// diatas dilakukan cara manual pke while tpi case diatas bisa lebih mudah pake for loop
fn array_itteration_forloop () {
    let array: [&str; 5] = ["A","B","C","D","E"];

    for i in array {
        println!("value : {}",i);
    }
}


#[test]
//type data range
//jarak antara start and end
//range itu type data collection like array
fn range () {
    let array: [&str; 5] =  ["A","B","C","D","E"];

    let range = 0..5;//itu tanda start end range
    println!("start : {}",range.start);
    println!("end: {}",range.end);

    for i in range {
        println!("value: {}", array[i])
    }
}

//Function
//memanggil function
fn say_hello() {
    println!("hello");
}

#[test]
fn test_hello () {
    say_hello();
}

//parameters
fn hello_name (fisrt_name: &str, last_name: &str) {
    println!("hello {} {}",fisrt_name, last_name)
}

#[test]
fn test_name () {
    hello_name ("kurosaki", "ichigo");
    hello_name ("uchiha", "bayu");
}

//return value
fn factorial_loop(n: i32) -> i32 {
    if n < 1 {
        return 0;
    }

    let mut result =1;
    for i in 1..=n { //ini range 1 smpe n
        result *= i;
    }

    result
}

#[test]
fn test_factorial () {
    let result = factorial_loop(5);
    println!("result : {}",result);

    let result = factorial_loop(-10);
    println!("result : {}",result);
}


//recursive function itu fungsi y memanggil drinya sendiri
fn print_text (value: String, times: u32) {
    if times ==0{
        return;
    } else {
        println!("{}",value)
    }

    print_text(value, times - 1);//memanggil dirinya sendiri
}

#[test]
fn test_print_text () {
    print_text(String::from("naruto"),10);
}

fn factorial_recrusive(n:u32) -> u32  {
    if n <=1 {
        return 1;
    }

    n * factorial_recrusive (n -1)
}

#[test]
fn test_factorial_recrusive () {
    let result = factorial_recrusive (5);
    println!("{}",result);
}

/* OWNERSHIP & FUNCTION
1. Tipe data yg disimpan di heap, ketika kita krm sbagai parameter maka secara otomatis ownership akan berpindah ke parameter  funtion yg di panggil
jadi karena ownershipnya berpindah maka owner dan value akan dihapus dan tidak bisa digunakan lagi
2. jika data di simpan di stack ketika dikrm sebagai parameter di function maka value akan di copy*/

fn print_number (number: i32) {
    println!("number : {}",number); // ini disimpan di stack karna fix size
}

fn hi (name: String) {
    println!("Hi, {}",name); //di simpan diheap
}

#[test]
fn test_hi (){
    let number = 10;
    print_number(number); // ketika ini dijalankan ternyata di copy dri let number = 10
    println!("number : {}",number); // dan ini tetap bisa diakses

    let name = String::from("didot");
    hi(name); //nah kalo ini ownership bakal di transfer dri let name itu ke hi(name)
    // println!("hi {}",name); //nah bedanya disini suah g bisa diakses karna ownership sudah di tranfer ke parameter hi(name)
}

/* RETURN VALUE OWNERSHIP
1.Value heap yg kita kembalikan di function secara otomatis ownershipnya dimiliki oleh pemanggil fungsi tsb
2. sedangkan jika value stack maka return value akan di copy oleh yg memanggil funtionnya */

fn full_name (fisrt_name: String, last_name: String) -> String {
    format!("{} {}",fisrt_name, last_name) //format itu untuk menggabungakan jdi full name
}

#[test]
fn test_fullname () {
    let fisrt_name = String::from("uchiha");
    let last_name = String::from("naruto");

    let name = full_name(fisrt_name,last_name); //saat disini ownership dri first_name dan last_name berpindah ke name sini
    println!("{}",name);
    // println!("{}",first_name); //jdi dsini dan dibawah g bisa lgi diakses karna ownership sudah berpindah
    // println!("{}",last_name);
}

/* MENGEMBALIKAN OWNERSHIP
Jika in case kita tidak ingin mengmabil ownership kita bisa kembalikan ownership dalam bentuk return value Tuple */

fn full_names (first_name: String, last_name: String) -> (String, String, String) {
    let full_name = format!("{} {}",first_name, last_name); //format itu untuk menggabungakan jdi full name

    (first_name, last_name, full_name)
}

#[test]
fn test_fullnames () {
    let first_name = String::from("Monster");
    let last_name = String::from("sigma");

    let (first_name, last_name, name) = full_names(first_name,last_name); 
    println!("{}",name);
    println!("{}",first_name); 
    println!("{}",last_name);
}

/* Jika kita tidak ingin mengambil ownership dri parameter maka tiap funtion kita harus membuat return value tuple
dan ini sangat menyulitkan bahkan jika di baca funtion sulit dimngerti
maka dari itu RUST menyedikana fitur REFERENCE */

/* Reference adalah Pointer (petunjuk) yg bisa ikuti lokasi ke data aslinya di heap maupun stack. datanya sendiri dimiliki varibel lain bukan si reference
untuk membuat reference bisa pake tanda & (and)
dan sblmnya  tipe data str selalu kit abuat dalam bentuk &str itu karna deafult reference ke str */

fn full_name_reference(first_name: &String, last_name: &String) -> String { //ini kita butuh datanya g butuh ownershipnya jdi tambhakan references
    format!("{} {}", first_name, last_name) //untuk menggabungkan jdi fullname
}

#[test]
fn test_reference () {
     // Kedua variabel memiliki ownership atas String masing-masing
    let first_name = String::from("Monster");
    let last_name = String::from("sigma");

     // Mengirim reference tanpa memindahkan ownership.
    let name = full_name_reference(&first_name,&last_name); 
    println!("{}",name);
    println!("{}",first_name); 
    println!("{}",last_name);
}

//Borrowing
/* when we make reference, that action we called borrowing
saat kita mencoba memodifikasivalue dri reference maka secara default hal itu tidak bisa dilakukan, jadi secara default reference immutable
walaupun variable ownernya mutable*/
// Mengubah value borrowing (error)

// fn change_value(value: &String) {
//     value.push_str("Test")   
// }

// #[test]
// fn test_change_value() {
//     let mut value = String::from("didit");
//     change_value(&value);
//     println!("{}",value);
// }

/* Mutable reference
pada case ketika ketika kita ingin memodifikasi value dri reference maka kita bisa pake mutable refernce (&mut),
namun ada ketentuan if use mutable reference, variable owner must mutable. if variable owner immutable maka  reference tidak bisa dilakukan.
dan untuk menajmin keamanan dalam satu waktu hanya diperbolehkan membuat satu mutable refernce dan tidak ada reference lainnya
Immutable dan mutable reference juga tidak boleh aktif bersamaan */

fn change_value2(value: &mut String) {
    value.push_str(" Test")   
}

#[test]
fn test_change_value2() {
    let mut value = String::from("didit");
    change_value2(&mut value);
    println!("{}",value);

    // buat contoh keamanan
    let valueborrowing1 = &mut value;
    // let valueborrowing2 = &mut value; // nah ini g bisa soalnya ada 2 mutable refernce dalam satu waktu
    change_value2(valueborrowing1);
    // change_value2(valueborrowing2);
    println!("{}",value);
}

/* Dangling pointer
kondisi dmna pointer reference menunjuk value yg tidak ada di memory
kondisi ini di rust tidak diperbolehkan , contoh ketika kita mengembalikan reference dalam function maka scra otomatis value akan di hapus karena sudah keluar dri scope
hasilnya pasti error*/ 

// fn get_fullname(first_name: &String, last_name: &String) -> &String { // -> ini kita ganti jadi dri String jadi Referene 7String itu g boleh
//     let name = format!("{} {}", first_name, last_name); //untuk menggabungkan jdi fullname
//     return &name
// }

// #[test]
// fn test_dangling () {
//      // Kedua variabel memiliki ownership atas String masing-masing
//     let first_name = String::from("Monster");
//     let last_name = String::from("sigma");

//      // Mengirim reference tanpa memindahkan ownership.
//     let name = get_fullname(&first_name,&last_name); 
//     println!("{}",name);
//     println!("{}",first_name); 
//     println!("{}",last_name);
// }

//soluisnya cukup kembalikan ownership ke string
fn get_fullname(first_name: &String, last_name: &String) -> String { 
    let name = format!("{} {}", first_name, last_name); //untuk menggabungkan jdi fullname
    return name
}

#[test]
fn test_dangling () {
     // Kedua variabel memiliki ownership atas String masing-masing
    let first_name = String::from("Monster");
    let last_name = String::from("sigma");

     // Mengirim reference tanpa memindahkan ownership.
    let name = get_fullname(&first_name,&last_name); 
    println!("{}",name);
    println!("{}",first_name); 
    println!("{}",last_name);
}