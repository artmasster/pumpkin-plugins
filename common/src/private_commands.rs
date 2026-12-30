//! Command arguments that must stay out of BlockLog and script events.
pub const PRIVATE: &[&str] = &[
    "login",
    "l",
    "register",
    "reg",
    "changepassword",
    "changepw",
    "unregister",
    "report",
    "reports",
    "redeem",
];
pub const AUTH_PRIVATE: &[&str] = &[
    "setpassword",
    "register",
    "login",
    "changepassword",
    "changepw",
    "unregister",
];
