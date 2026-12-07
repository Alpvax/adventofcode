use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::{Ident, LitStr, Token, parse::{Parse, ParseStream}};
use std::path::Path;

struct InputOptions {
    tests: Vec<InputEntry>,
    has_test_parts: bool,
    // test_counts: (usize, usize, usize),
    initial: InputEntry,
    part2: Option<InputEntry>,
}
struct InputEntry {
    attrs: Vec<syn::Attribute>,
    ident: Option<Ident>,
    s: LitStr,
    load: LoadOrLitToken,
    part: PartFilter,
}
enum LoadOrLitToken {
    Load(Token![:]),
    Lit(Token![=]),
}
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum PartFilter {
    /// Will count as All for output
    #[default]
    Unspecified = 0,
    /// Only part 1
    Part1 = 1,
    /// Only part 2
    Part2 = 2,
    /// Both parts
    All = 3,
}
impl PartFilter {
    fn has_p1(&self) -> bool {
        !matches!(self, Self::Part2)
    }
    fn has_p2(&self) -> bool {
        !matches!(self, Self::Part1)
    }
    fn has_both(&self) -> bool {
        matches!(self, Self::All | Self::Unspecified)
    }
    fn is_partial(&self) -> bool {
        matches!(self, Self::Part1 | Self::Part2)
    }
}
impl core::ops::BitOr for PartFilter {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        match (self as u8) | (rhs as u8) {
            0 => Self::Unspecified,
            1 => Self::Part1, 
            2 => Self::Part2,
            _ => Self::All,
        }
    }
}
impl Parse for PartFilter {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let l = input.lookahead1();
        if l.peek(syn::LitInt) {
            Ok(match input.parse::<syn::LitInt>()?.base10_parse::<u8>()? {
                1 => Self::Part1,
                2 => Self::Part2,
                _ => Err(syn::Error::new(input.span(), "Invalid part argument (1 or 2)"))?,
            })
        } else if l.peek(LitStr) {
            Ok(match input.parse::<LitStr>()?.value().to_ascii_lowercase().as_str() {
                "1" | "p1" | "part1" => Self::Part1,
                "2" | "p2" | "part2" => Self::Part2,
                _ => Err(syn::Error::new(input.span(), "Invalid part argument (1 or 2)"))?
            })
        } else {
            Err(l.error())
        }
    }
}
impl Parse for InputOptions {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let span = input.span();
        let mut tests = Vec::new();
        let mut has_test_parts = false;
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
                let mut part = PartFilter::default();
                match input.call(syn::Attribute::parse_outer) {
                    Ok(v) => {
                        for att in v {
                            let path = att.path();
                            if path.is_ident("test") {
                                test = true;
                            } else if path.is_ident("part") {
                                match att.parse_args_with(|tokens: ParseStream| syn::punctuated::Punctuated::<PartFilter, Token![,]>::parse_terminated(tokens)) {
                                    Ok(args) => {
                                        part = args.into_iter().fold(part, |p, i| p | i);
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
                has_test_parts |= part.is_partial();
                // match part {
                //     PartFilter::Part1 => test_counts.1 += 1,
                //     PartFilter::Part2 => test_counts.2 += 1,
                //     // 0 | 3
                //     _ => test_counts.0 += 1,
                // }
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
                    has_test_parts,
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
impl ToTokens for InputOptions {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        let mut all_tests = Vec::new();
        let mut p1_tests = Vec::new();
        let mut p2_tests = Vec::new();
        for test in &self.tests {
            let attrs = &test.attrs;
            let mut value = test.value();
            if let Some(name) = &test.ident {
                tokens.extend(quote! {
                    #(#attrs)*
                    const #name: &str = #value;
                });
                // Use pointer rather than duplicating the input
                value = quote! {
                    &#name
                };
            }
            if self.has_test_parts {
                if test.part.has_p1() {
                    p1_tests.push(value.clone());
                }
                if test.part.has_p2() {
                    p2_tests.push(value);
                }
            } else {
                all_tests.push(value);
            }
        }
        if !all_tests.is_empty() {
            let c = all_tests.len();
            tokens.extend(quote! {
                const ALL_TEST_INPUTS: [&str; #c] = [#(#all_tests,)*];
            });
        }
        if !p1_tests.is_empty() {
            let c = p1_tests.len();
            tokens.extend(quote! {
                const PART1_TEST_INPUTS: [&str; #c] = [#(#p1_tests,)*];
            });
        }
        if !p2_tests.is_empty() {
            let c = p2_tests.len();
            tokens.extend(quote! {
                const PART2_TEST_INPUTS: [&str; #c] = [#(#p2_tests,)*];
            });
        }
        if let Some(p2) = &self.part2 {
            let p1_name = self.initial.ident.clone().unwrap_or_else(|| syn::parse_quote!(PART1_INPUT));
            let p1_attrs = &self.initial.attrs;
            let p1_value = self.initial.value();
            let p2_name = p2.ident.clone().unwrap_or_else(|| syn::parse_quote!(PART2_INPUT));
            let p2_attrs = &p2.attrs;
            let p2_value = p2.value();
            tokens.extend(quote! {
                #(#p1_attrs)*
                const #p1_name: &str = #p1_value;
                #(#p2_attrs)*
                const #p2_name: &str = #p2_value;
            });
        } else {
            let name = self.initial.ident.clone().unwrap_or_else(|| syn::parse_quote!(INPUT));
            let attrs = &self.initial.attrs;
            let value = self.initial.value();
            tokens.extend(quote! {
                #(#attrs)*
                const #name: &str = #value;
            });
        }
    }
}
impl InputEntry {
    // fn named_tokens(&self) -> Option<TokenStream> {
    //     if let Some(name) = &self.ident {
    //         let attrs = &self.attrs;
    //         let value = self.value();
    //         Some(quote! {
    //             #(#attrs)*
    //             const #name: &str = #value;
    //         })
    //     } else {
    //         None
    //     }
    // }
    fn value(&self) -> TokenStream {
        let s = &self.s;
        match &self.load {
            LoadOrLitToken::Load(_) => quote! { include_str!(#s) },
            LoadOrLitToken::Lit(_) => s.to_token_stream(),
        }
    }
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
            .and_then(std::ffi::OsStr::to_str)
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
pub fn aoc_input(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let parsed = syn::parse_macro_input!(input as InputOptions);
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
