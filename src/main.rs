mod user;
mod request;
mod format;
mod custom_date;

fn main() {
    //Я пододавала паб до деяких функцій та структур, аби можна було відобразити все в одному проєкті
    user::run();
    request::run();
    format::run();
    custom_date::run();
}