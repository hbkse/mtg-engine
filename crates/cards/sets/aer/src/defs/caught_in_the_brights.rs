use crate::ids::CAUGHT_IN_THE_BRIGHTS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Caught in the Brights: Enchant creature
// Enchanted creature can't attack or block.
// When a Vehicle you control attacks, exile enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CAUGHT_IN_THE_BRIGHTS,
        "Caught in the Brights",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::permanent().subtype("Vehicle").you_control()),
            vec![],
            Effect::exile(Objects::Attached),
        )
        .with_text("When a Vehicle you control attacks, exile enchanted creature."),
    )
}
