use crate::ids::ASHCOAT_BEAR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Ashcoat Bear: Flash (You may cast this spell any time you could cast an instant.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ASHCOAT_BEAR, "Ashcoat Bear", "{1}{G}", &["Bear"], 2, 2)
        .with_keywords(&[Keyword::Flash])
}
