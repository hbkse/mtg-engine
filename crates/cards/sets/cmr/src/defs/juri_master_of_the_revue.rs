use crate::helpers::*;
use crate::ids::JURI_MASTER_OF_THE_REVUE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Juri, Master of the Revue: Whenever you sacrifice a permanent, put a +1/+1 counter on Juri.
// When Juri dies, it deals damage equal to its power to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JURI_MASTER_OF_THE_REVUE,
        "Juri, Master of the Revue",
        "{B}{R}",
        &["Human", "Shaman"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(ObjectFilter::permanent().you_control()),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("Whenever you sacrifice a permanent, put a +1/+1 counter on Juri."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::any_target()],
            // Rule 608.2h: its power as it last existed.
            deals_its(Objects::This, DamageTo::Target(0), Quantity::Power),
        )
        .with_text("When Juri dies, it deals damage equal to its power to any target."),
    )
}
