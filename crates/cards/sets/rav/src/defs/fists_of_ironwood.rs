use crate::helpers::*;
use crate::ids::FISTS_OF_IRONWOOD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Fists of Ironwood: Enchant creature
// When this Aura enters, create two 1/1 green Saproling creature tokens.
// Enchanted creature has trample.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FISTS_OF_IRONWOOD,
        "Fists of Ironwood",
        "{1}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("rav", token_ids::SAPROLING), 2))
            .with_text("When this Aura enters, create two 1/1 green Saproling creature tokens."),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
}
