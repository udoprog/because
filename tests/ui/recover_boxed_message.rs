// Using an error after a mistake only reports the mistake, also when the message
// is in a box.

use because::Context;

mod default_value {
    #[derive(because::Error)]
    pub struct Error {
        #[error(boxed)]
        pub message: Box<Message>,
        pub source: Option<Source>,
        pub retries: u32 = 3,
    }

    #[derive(because::Message)]
    #[message("Failed")]
    pub struct Message;

    #[derive(Debug, because::Source)]
    pub enum Source {
        ParseInt(std::num::ParseIntError),
    }
}

mod wrong_marker {
    #[derive(because::Error)]
    pub struct Error {
        #[error(box)]
        pub message: Box<Message>,
    }

    #[derive(because::Message)]
    #[message("Failed")]
    pub struct Message;
}

mod misplaced_marker {
    #[derive(because::Error)]
    #[error(boxed)]
    pub struct Error {
        pub message: Box<Message>,
    }

    #[derive(because::Message)]
    #[message("Failed")]
    pub struct Message;
}

mod not_boxed {
    #[derive(because::Error)]
    pub struct Error {
        #[error(boxed)]
        pub message: Message,
    }

    #[derive(because::Message)]
    #[message("Failed")]
    pub struct Message;
}

mod wrong_message {
    #[derive(because::Error)]
    pub struct Error {
        #[error(boxed)]
        pub message: Box<Message>,
    }

    #[derive(because::Message)]
    pub struct Message;
}

mod generic {
    #[derive(because::Error)]
    pub struct Error<T> {
        #[error(boxed)]
        pub message: Box<Message<T>>,
    }

    #[derive(because::Message)]
    #[message("Failed")]
    pub struct Message<T>(pub T);
}

fn default_value() -> Result<u32, default_value::Error> {
    let number = "x".parse::<u32>().context(default_value::Message)?;
    None::<u32>.with_context(|| default_value::Message)?;
    Err(default_value::Message)?;
    Ok(number)
}

fn wrong_marker() -> Result<(), wrong_marker::Error> {
    None::<u32>.context(wrong_marker::Message)?;
    Err(wrong_marker::Message)?;
    Ok(())
}

fn misplaced_marker() -> Result<(), misplaced_marker::Error> {
    None::<u32>.context(misplaced_marker::Message)?;
    Err(misplaced_marker::Message)?;
    Ok(())
}

fn not_boxed() -> Result<(), not_boxed::Error> {
    None::<u32>.context(not_boxed::Message)?;
    Err(not_boxed::Message)?;
    Ok(())
}

fn wrong_message() -> Result<(), wrong_message::Error> {
    None::<u32>.context(wrong_message::Message)?;
    Err(wrong_message::Message)?;
    Ok(())
}

fn generic() -> Result<(), generic::Error<u32>> {
    None::<u32>.context(generic::Message(1))?;
    Err(generic::Message(1))?;
    Ok(())
}

fn main() {
    println!("{}", default_value().unwrap_err());
    println!("{}", wrong_marker().unwrap_err());
    println!("{}", misplaced_marker().unwrap_err());
    println!("{}", not_boxed().unwrap_err());
    println!("{}", wrong_message().unwrap_err());
    println!("{}", generic().unwrap_err());
}
