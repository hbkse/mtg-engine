use crate::helpers::*;
use crate::ids::ROUSING_READ;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Rousing Read: Enchant creature
// When this Aura enters, draw two cards, then discard a card.
// Enchanted creature gets +1/+1 and has flying.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ROUSING_READ,
        "Rousing Read",
        "{2}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![Effect::draw(2), discard(1)]))
            .with_text("When this Aura enters, draw two cards, then discard a card."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
}
