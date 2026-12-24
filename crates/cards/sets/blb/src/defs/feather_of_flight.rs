use crate::ids::FEATHER_OF_FLIGHT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Feather of Flight: Flash
// Enchant creature
// When this Aura enters, draw a card.
// Enchanted creature gets +1/+0 and has flying.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FEATHER_OF_FLIGHT,
        "Feather of Flight",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this Aura enters, draw a card."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
}
