use crate::ids::PIOUS_INTERDICTION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pious Interdiction: Enchant creature
// When this Aura enters, you gain 2 life.
// Enchanted creature can't attack or block.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PIOUS_INTERDICTION,
        "Pious Interdiction",
        "{3}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(2))
            .with_text("When this Aura enters, you gain 2 life."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
}
