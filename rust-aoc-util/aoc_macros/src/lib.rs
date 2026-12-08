use proc_macro2::{Span, TokenStream};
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
    // fn has_both(&self) -> bool {
    //     matches!(self, Self::All | Self::Unspecified)
    // }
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
        let (input_dir, year, day) = resolve_workspace_input_dir();
        let span = input.span();
        let mut tests = Vec::new();
        let mut has_test_parts = false;
        let mut initial = None;
        let mut part2 = None;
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
            if input.peek(Ident) {
                ident = input.parse()?;
            } else if input.peek(Token![_]) {
                let _ = input.parse::<Token![_]>()?;
            }
            let l = input.lookahead1();
            let (load, s) = if l.peek(Token![:]) {
                (
                    LoadOrLitToken::Load(input.parse().unwrap()),
                    {
                        let s = match input.parse::<LitStr>() {
                            Ok(s) => s,
                            Err(e) => {
                                push_err(e);
                                return Err(error.unwrap());
                            },
                        };
                        let mut path = input_dir.join(s.value());
                            if path.extension().is_none() {
                            path.set_extension("txt");
                        }
                        match path.into_string() {
                            Ok(path) => LitStr::new(&path, Span::call_site()),
                            Err(e) => {
                                push_err(syn::Error::new(span, format!("Could not convert input file path to string! \"{}\"", e.display())));
                                return Err(error.unwrap());
                            },
                        }
                    }
                )
            } else if l.peek(Token![=]) {
                (
                    LoadOrLitToken::Lit(input.parse().unwrap()),
                    match input.parse::<LitStr>() {
                        Ok(s) => s,
                        Err(e) => {
                            push_err(e);
                            return Err(error.unwrap());
                        },
                    },
                )
            } else {
                push_err(l.error());
                return Err(error.unwrap());
            };
            let entry = InputEntry {
                attrs,
                ident,
                s,
                load,
                part,
            };
            if test {
                tests.push(entry);
            } else if initial.is_none() {
                initial = Some(entry);
            } else if part2.is_none() {
                part2 = Some(entry);
            } else {
                push_err(syn::Error::new(entry_span, "Cannot have more than 2 non-test inputs!"));
            }
            // Allow terminating with ',' or ';'
            if l.peek(Token![,]) {
                let _ = input.parse::<Token![,]>();
            } else if l.peek(Token![;]) {
                let _ = input.parse::<Token![,]>();
            }
        }
        let initial = match initial {
            Some(initial) => initial,
            _ => {
                let s = match input_dir.join(year).join(format!("{day:02}.txt")).into_string() {
                    Ok(path) => LitStr::new(&path, Span::call_site()),
                    Err(e) => {
                        push_err(syn::Error::new(span, format!("Could not convert input file path to string! \"{}\"", e.display())));
                        return Err(error.unwrap());
                    },
                };
                InputEntry {
                    attrs: Vec::new(),
                    ident: None,
                    s,
                    load: LoadOrLitToken::Load(Default::default()),
                    part: PartFilter::All,
                }
            }
        };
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
            let p1_eq = self.initial.load_token();
            let p1_value = self.initial.value();
            let p2_name = p2.ident.clone().unwrap_or_else(|| syn::parse_quote!(PART2_INPUT));
            let p2_attrs = &p2.attrs;
            let p2_eq = p2.load_token();
            let p2_value = p2.value();
            tokens.extend(quote! {
                #(#p1_attrs)*
                const #p1_name: &str #p1_eq #p1_value;
                #(#p2_attrs)*
                const #p2_name: &str #p2_eq #p2_value;
            });
        } else {
            let name = self.initial.ident.clone().unwrap_or_else(|| syn::parse_quote!(INPUT));
            let attrs = &self.initial.attrs;
            let eq = self.initial.load_token();
            let value = self.initial.value();
            tokens.extend(quote! {
                #(#attrs)*
                const #name: &str #eq #value;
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
    fn load_token(&self) -> Token![=] {
        match &self.load {
            LoadOrLitToken::Load(colon) => Token![=](colon.span),
            LoadOrLitToken::Lit(eq) => *eq,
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
        if let Ok(s) = std::env::var("CARGO_BIN_NAME") {
            if let Some(day) = s.strip_prefix("day") {
                day.parse().expect("binary must end with day number")
            } else {
                panic!("must be called from a binary starting with 'day'\nBIN={:?}", std::env::var("CARGO_BIN_NAME"));
            }
        } else if let Some(path) = Span::call_site().local_file() {
            let parts = path.into_iter().take(3).collect::<Vec<_>>();
            if parts.len() > 2 && parts[0] == "src" && parts[1] == "bin" && let Some(path) = parts[2].to_str() {
                path.parse().expect("binary must end with day number")
            } else {
                panic!("must be called from a binary starting with 'day'\npath=\"{}\"", path.display());
            }
        } else if std::env::var_os("RUST_ANALYZER_INTERNALS_DO_NOT_USE").is_some()
            && std::env::var_os("CARGO_BIN_NAME").is_none()
        {
            0
        } else {
            panic!("Unable to determine day from current file! Specify the input file path manually\nBIN={:?}\npath={}", std::env::var("CARGO_BIN_NAME"), Span::call_site().file())
        }
    )
}

#[proc_macro]
pub fn aoc_input(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let parsed = syn::parse_macro_input!(input as InputOptions);

    parsed.to_token_stream().into()
}
