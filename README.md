# Complex period comparisons

[![Latest version on crates.io](https://img.shields.io/crates/v/spatie-period.svg?style=flat-square)](https://crates.io/crates/spatie-period)
[![Tests](https://img.shields.io/github/actions/workflow/status/spatie/period-rust/ci.yml?branch=main&style=flat-square)](https://github.com/spatie/period-rust/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](https://github.com/spatie/period-rust/blob/main/LICENSE.md)
[![Total downloads](https://img.shields.io/crates/d/spatie-period.svg?style=flat-square)](https://crates.io/crates/spatie-period)

Compare date ranges and calculate overlaps, gaps and differences between periods.

```rust
# use spatie_period::Period;
# fn main() -> Result<(), spatie_period::Error> {
let period = Period::make("2021-01-01", "2021-01-31")?;

assert_eq!(period.length()?, 31);
# Ok(())
# }
```

## Support us

[<img src="https://spatie.be/github-ad-image/period-rust.jpg" width="419px" />](https://spatie.be/github-ad-click/period-rust)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Documentation

All documentation is available [on our documentation site](https://spatie.be/docs/period-rust/v1/introduction).

You can install the package with Cargo:

```sh
cargo add spatie-period
```

## Testing

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

## Changelog

Please see [CHANGELOG](CHANGELOG.md) for more information on what has changed recently.

## Contributing

Please see [CONTRIBUTING](CONTRIBUTING.md) for details.

## Security vulnerabilities

Please review [our security policy](SECURITY.md) on how to report security vulnerabilities.

## Credits

- [Brent Roose](https://github.com/brendt), author of the [PHP package](https://github.com/spatie/period)
- [Freek Van der Herten](https://github.com/freekmurze)
- [All contributors](https://github.com/spatie/period-rust/graphs/contributors)

## License

The MIT License (MIT). See [LICENSE.md](https://github.com/spatie/period-rust/blob/main/LICENSE.md).
