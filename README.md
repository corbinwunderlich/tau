# tau

tau is a work-in-progress language. Its aim is to be a modern replacement for the Lua. The language is designed to be easily embeddable within other programs, even runnable on microcontrollers, and will hopefully eventually be even easier and safer than Lua to embed within other software. It is designed to have a modern, unambiguous syntax, and useful error messages for the beginners that often learn these scripting languages as their first languages. You can track the progress of tau with the `tau check <FILES>` command, or by using `cargo run check <FILES>`. Code examples can be found in the test suite. Here is a quick tau program:

```tau
func add(a Int, b Int) Int {
    var result Int = a + b # no semicolons! (you can still add them though)

    return result
}

func min(a Int, b Int) Int {
    return if a < b { return a } else { return b } # if blocks can be used as expressions within return statements
}
```
