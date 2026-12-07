use proc_macro::TokenStream;
use syn::{Ident, LitStr, Token, parse::{Parse, ParseStream}};
use std::path::Path;

struct InputOptions {
    tests: Vec<InputEntry>,
    initial: InputEntry,
    part2: Option<InputEntry>,
}
struct InputEntry {
    attrs: Vec<syn::Attribute>,
    ident: Option<Ident>,
    s: LitStr,
    load: LoadOrLitToken,
    part: u8,
}
enum LoadOrLitToken {
    Load(Token![:]),
    Lit(Token![=]),
}
impl Parse for InputOptions {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let span = input.span();
        let mut tests = Vec::new();
        let mut parts = [None, None];
        let mut error = None::<syn::Error>;
        let mut push_err = |err: syn::Error| {
            if let Some(e) = &mut error {
                e.combine(err);
            } else {
                error = Some(err);
            }
        };
        while !input.is_empty() {
            // Parse attributes, strip "test" and "part" attributes and passthrough the rest
            let (attrs, test, part) = {
                let mut attrs = Vec::new();
                let mut test = false;
                let mut part = 0u8;
                match input.call(syn::Attribute::parse_outer) {
                    Ok(v) => {
                        for att in v {
                            let path = att.path();
                            if path.is_ident("test") {
                                test = true;
                            } else if path.is_ident("part") {
                                match att.parse_args_with(|tokens: ParseStream| {
                                    syn::punctuated::Punctuated::<u8, Token![,]>::parse_terminated_with(tokens, |tokens: ParseStream| {
                                        let l = tokens.lookahead1();
                                        if l.peek(syn::LitInt) {
                                            let i = tokens.parse::<syn::LitInt>()?.base10_parse::<u8>()?;
                                            if i != 0 && i < 3 {
                                                Ok(i)
                                            } else {
                                                Err(syn::Error::new(tokens.span(), "Invalid part argument (1 or 2)"))
                                            }
                                        } else if l.peek(LitStr) {
                                            match tokens.parse::<LitStr>()?.value().as_str() {
                                                "1" => Ok(1),
                                                "2" => Ok(2),
                                                _ => Err(syn::Error::new(tokens.span(), "Invalid part argument (1 or 2)"))
                                            }
                                        } else {
                                            Err(l.error())
                                        }
                                    })
                                }) {
                                    Ok(args) => {
                                        part |= args.iter().fold(0, |p, i| p | i);
                                    }
                                    Err(e) => push_err(e),
                                }
                            } else {
                                attrs.push(att);
                            }
                        }
                    },
                    Err(e) => push_err(e),
                }
                (attrs, test, part)
            };
            let entry_span = input.span();
            let mut ident = None::<Ident>;
            let l = input.lookahead1();
            if l.peek(Ident) {
                ident = input.parse()?;
            }
            let load = if l.peek(Token![:]) {
                LoadOrLitToken::Load(input.parse().unwrap())
            } else if l.peek(Token![=]) {
                LoadOrLitToken::Lit(input.parse().unwrap())
            } else {
                push_err(l.error());
                return Err(error.unwrap());
            };
            if l.peek(LitStr) {
                let entry = InputEntry {
                    attrs,
                    ident,
                    s: input.parse()?,
                    load,
                    part,
                };
                if test {
                    tests.push(entry);
                } else if parts[0].is_none() {
                    parts[0] = Some(entry);
                } else if parts[1].is_none() {
                    parts[1] = Some(entry);
                } else {
                    push_err(syn::Error::new(entry_span, "Cannot have more than 2 non-test inputs!"));
                }
            }
            // Allow terminating with ',' or ';'
            if l.peek(Token![,]) {
                let _ = input.parse::<Token![,]>();
            } else if l.peek(Token![;]) {
                let _ = input.parse::<Token![,]>();
            }
        }
        let [initial, part2] = parts;
        if let Some(initial) = initial {
            if let Some(e) = error {
                Err(e)
            } else {
                Ok(Self {
                    tests,
                    initial,
                    part2,
                })
            }
        } else {
            push_err(syn::Error::new(span, "Parsing the path from the file path currently not yet implemented!"));
            Err(error.unwrap())
        }
    }
}

#[proc_macro]
pub fn aoc_input(input: TokenStream) -> TokenStream {
    // Get the calling crate's directory (".../workspace/<year>")
    let manifest_path = Path::new(&std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set"));

    let year = manifest_path.file_name().expect("crate has no directory name").to_str().expect("non-utf8 crate directory");
    let workspace_root = manifest_path.parent().expect("Unable to find workspace root");

    let day: u8 = std::env::var("CARGO_BIN_NAME")
        .expect("include_input! must be called from a binary target")
        .strip_prefix("day")
        .expect("binary name must start with 'day'")
        .parse()
        .expect("binary name must end with a valid number");

    // 4. Build ".../workspace/input/2025/1.txt" and emit `include_str!(...)`
    let input_path = workspace_root
        .join("input")
        .join(year)
        .join(format!("{day}.txt"));

    let path_str = input_path.to_str().expect("invalid UTF-8 in input path");
    format!("include_str!({path_str:?})").parse().unwrap()
}

fn resolve_workspace_input_dir() -> (std::path::PathBuf, String, u8) {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set");
    let manifest_path = Path::new(&manifest_dir);
    (
        manifest_path
            .parent()
            .expect("missing workspace root")
            .join("input"),
        manifest_path
            .file_name()
            .and_then(|n| n.to_str())
            .expect("invalid year directory")
            .to_string(),
        std::env::var("CARGO_BIN_NAME").ok()
            .and_then(|s| s.strip_prefix("day").map(ToOwned::to_owned))
            .expect("must be called from a binary starting with 'day'")
            .parse()
            .expect("binary must end with day number"),
    )
}

#[proc_macro]
pub fn aoc_input(input: TokenStream) -> TokenStream {
    let parsed = parse_macro_input!(input as AocInputList);
    let (input_dir, year, day) = resolve_workspace_input_dir();

    let mut const_defs = Vec::new();
    let mut test_entries = Vec::new();

    for entry in parsed.entries {
        let ident = &entry.ident;
        let name_str = ident.to_string();

        // Build the RHS expression (`include_str!(...)` or literal string)
        let value_expr = match entry.source {
            InputSource::DefaultFile => {
                let full_path = input_dir.join(&year).join(format!("{day:02}.txt"));
                let path_str = full_path.to_str().expect("invalid UTF-8 path");
                quote! { include_str!(#path_str) }
            }
            InputSource::CustomFile(rel_lit) => {
                let full_path = input_dir.join(rel_lit.value());
                let path_str = full_path.to_str().expect("invalid UTF-8 path");
                quote! { include_str!(#path_str) }
            }
            InputSource::Inline(str_lit) => {
                quote! { #str_lit }
            }
        };

        if entry.is_test {
            // Test constants are only compiled under `#[cfg(test)]`
            const_defs.push(quote! {
                #[cfg(test)]
                const #ident: &str = #value_expr;
            });
            test_entries.push(quote! {
                (#name_str, #ident)
            });
        } else {
            const_defs.push(quote! {
                const #ident: &str = #value_expr;
            });
        }
    }

    // Generate `const TESTS: &[(&str, &str)]` if any `#[test]` entries were provided
    let tests_array = if !test_entries.is_empty() {
        quote! {
            #[cfg(test)]
            const TESTS: &[(&str, &str)] = &[
                #(#test_entries),*
            ];
        }
    } else {
        quote! {}
    };

    quote! {
        #(#const_defs)*
        #tests_array
    }
    .into()
}
