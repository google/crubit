// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use ctor::CtorNew;

fn main() {
    let sum = cpp_lib::Add(1, 2);
    assert_eq!(sum, 3);
    println!("Successfully linked Crubit-generated Rust API: {sum}");

    let mut counter = cpp_lib::Counter { value: 10 };
    counter.Increment(5);
    assert_eq!(counter.Value(), 15);
    println!("Counter value after increment: {}", counter.Value());

    let greeting = cpp_lib::Greet(cc_std::std::string_wrapper::from("Crubit"));
    assert_eq!(greeting.to_str().unwrap(), "Hello, Crubit!");
    println!("Successfully used C++ std::string: {}", greeting.display());

    // Use unmodified `@abseil-cpp//absl/time:time` types and Crubit-generated
    // operator traits (`-`, `+`, `==`) directly from Rust and across `cpp_lib`.
    let start = time::absl::FromUnixSeconds(1_700_000_000);
    let end = cpp_lib::AddMinutes(start, 90);
    let elapsed = end - start;
    assert_eq!(time::absl::ToInt64Minutes(elapsed), 90);
    assert_eq!(time::absl::FormatDuration(elapsed).to_str().unwrap(), "1h30m");
    let doubled = elapsed + elapsed;
    assert_eq!(time::absl::ToInt64Minutes(doubled), 180);
    println!("Abseil elapsed duration: {}", time::absl::FormatDuration(elapsed).display());

    // Construct a non-copyable, non-movable (`!Unpin`) `re2::RE2` from
    // unmodified `@re2//:re2` in place on the stack with `ctor::emplace!`,
    // inspect its methods, and pass `&RE2` back into C++.
    let pattern = ctor::emplace!(cc_std::std::string::ctor_new("([a-z]+)-([0-9]+)"));
    let re = ctor::emplace!(re2::re2::RE2::ctor_new(&*pattern));
    assert!(re.ok());
    assert_eq!(re.NumberOfCapturingGroups(), 2);
    assert!(cpp_lib::FullMatch(&*re, cc_std::std::string_wrapper::from("crubit-2026")));
    assert!(!cpp_lib::FullMatch(&*re, cc_std::std::string_wrapper::from("not-a-match!")));
    println!("RE2 matched with {} capturing groups", re.NumberOfCapturingGroups());
}
