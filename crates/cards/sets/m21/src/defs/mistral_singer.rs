use crate::ids::MISTRAL_SINGER;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;

// Mistral Singer: Flying
// Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MISTRAL_SINGER, "Mistral Singer", "{2}{U}", &["Siren"], 2, 2)
        .with_keywords(&[Flying])
        .with_ability(Ability::prowess())
}
