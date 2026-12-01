//! Meeting clock times. VibeHex: they follow the Mac's own 12- or 24-hour
//! setting (System Settings › General › Date & Time, or the region's
//! format), whatever the interface language; Hex follows the language
//! (English 12-hour, every other 24-hour).

/// A meeting clock time: `13:05` where the Mac uses a 24-hour clock,
/// otherwise `1:05 PM`.
pub(crate) fn clock_time(hour: u32, minute: u32) -> String {
    if twenty_four_hour() {
        format!("{hour:02}:{minute:02}")
    } else {
        twelve_hour_clock(hour, minute)
    }
}

/// `1:05 PM`: English's 12-hour clock in any language, for reading titles
/// and dates written before meeting times followed the language.
pub(crate) fn twelve_hour_clock(hour: u32, minute: u32) -> String {
    let period = if hour < 12 { "AM" } else { "PM" };
    let hour = match hour % 12 {
        0 => 12,
        hour => hour,
    };
    format!("{hour}:{minute:02} {period}")
}

/// VibeHex: whether the Mac shows times on a 24-hour clock, read once.
/// Other OSes keep the 12-hour clock; a test reads what
/// [`pretend_twenty_four_hour`] set, else the 12-hour clock.
fn twenty_four_hour() -> bool {
    #[cfg(test)]
    {
        TWENTY_FOUR.get()
    }
    #[cfg(all(target_os = "macos", not(test)))]
    {
        static TWENTY_FOUR: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *TWENTY_FOUR.get_or_init(|| {
            use objc2_foundation::{NSDateFormatter, NSLocale, NSString};
            let locale = NSLocale::currentLocale();
            let format = NSDateFormatter::dateFormatFromTemplate_options_locale(
                &NSString::from_str("j"),
                0,
                Some(&locale),
            );
            format.is_some_and(|format| !format.to_string().contains('a'))
        })
    }
    #[cfg(all(not(target_os = "macos"), not(test)))]
    {
        false
    }
}

#[cfg(test)]
thread_local! {
    static TWENTY_FOUR: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// In a test, this thread reads times on a 24-hour clock (`on`) until the
/// guard drops.
#[cfg(test)]
pub(crate) fn pretend_twenty_four_hour(on: bool) -> impl Drop {
    struct Guard(bool);
    impl Drop for Guard {
        fn drop(&mut self) {
            TWENTY_FOUR.set(self.0);
        }
    }
    let before = TWENTY_FOUR.replace(on);
    Guard(before)
}
