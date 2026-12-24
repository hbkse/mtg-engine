use crate::ids::ANGELIC_GIFT;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Angelic Gift: Enchant creature
// When this Aura enters, draw a card.
// Enchanted creature has flying.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ANGELIC_GIFT,
        "Angelic Gift",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this Aura enters, draw a card."),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
}
