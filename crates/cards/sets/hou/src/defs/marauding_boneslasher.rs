use crate::helpers::*;
use crate::ids::MARAUDING_BONESLASHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Marauding Boneslasher: This creature can't block unless you control another Zombie.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARAUDING_BONESLASHER,
        "Marauding Boneslasher",
        "{2}{B}",
        &["Zombie", "Minotaur"],
        3,
        3,
    )
    .with_ability(self_static(
        Condition::Not(Box::new(control_at_least(
            ObjectFilter::permanent()
                .subtype("Zombie")
                .you_control()
                .other(),
            1,
        ))),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        },
    ))
}
