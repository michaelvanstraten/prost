use proc_macro2::TokenStream;
use quote::quote;
use syn::DeriveInput;

pub trait DeriveMessage {
    fn message_implementation(&self) -> TokenStream;

    fn derive_message(&self, input: &DeriveInput) -> TokenStream {
        let implementation = self.message_implementation();

        let ident = &input.ident;

        quote! {
            impl ::Message for #ident {
                fn pull<K, F>(key: K, field: Option<F>, pipe: &mut ::redify::__private::Pipeline)
                where
                    K: ::redis::ToRedisArgs + ::std::fmt::Display,
                    F: ::redis::ToRedisArgs + ::std::fmt::Display
                {
                    #implementation
                }
            }
        }
    }
}
