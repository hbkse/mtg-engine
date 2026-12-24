use crate::ids::DIVINE_FAVOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Divine Favor: Enchant creature
// When this Aura enters, you gain 3 life.
// Enchanted creature gets +1/+3.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DIVINE_FAVOR,
        "Divine Favor",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(3))
            .with_text("When this Aura enters, you gain 3 life."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 3))
}
