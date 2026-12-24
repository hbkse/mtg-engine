use crate::ids::RECUMBENT_BLISS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Recumbent Bliss: Enchant creature
// Enchanted creature can't attack or block.
// At the beginning of your upkeep, you may gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        RECUMBENT_BLISS,
        "Recumbent Bliss",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_life(1)),
            },
        )
        .with_text("At the beginning of your upkeep, you may gain 1 life."),
    )
}
