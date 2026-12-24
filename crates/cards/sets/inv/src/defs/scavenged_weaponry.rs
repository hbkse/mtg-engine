use crate::ids::SCAVENGED_WEAPONRY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Scavenged Weaponry: Enchant creature
// When this Aura enters, draw a card.
// Enchanted creature gets +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SCAVENGED_WEAPONRY,
        "Scavenged Weaponry",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::draw(1))
            .with_text("When this Aura enters, draw a card."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
}
