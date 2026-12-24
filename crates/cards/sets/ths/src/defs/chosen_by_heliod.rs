use crate::ids::CHOSEN_BY_HELIOD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Chosen by Heliod: Enchant creature
// When this Aura enters, draw a card.
// Enchanted creature gets +0/+2.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CHOSEN_BY_HELIOD,
        "Chosen by Heliod",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this Aura enters, draw a card."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 2))
}
