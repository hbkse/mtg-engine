use crate::helpers::*;
use crate::ids::FUTURE_FLIGHT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Future Flight: Enchant creature
// When this Aura enters, draw two cards.
// Enchanted creature gets +2/+0 and has flying. (It can't be blocked except by creatures with flying or reach.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FUTURE_FLIGHT,
        "Future Flight",
        "{2}{U}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::draw(2)).with_text("When this Aura enters, draw two cards."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
}
