use crate::helpers::*;
use crate::ids::ZHAO_RUTHLESS_ADMIRAL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Zhao, Ruthless Admiral: Firebending 2 (Whenever this creature attacks, add {R}{R}. This mana lasts until end of combat.)
// Whenever you sacrifice another permanent, creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZHAO_RUTHLESS_ADMIRAL,
        "Zhao, Ruthless Admiral",
        "{2}{B/R}{B/R}",
        &["Human", "Soldier"],
        3,
        4,
    )
    .legendary()
    .with_ability(Ability::firebending(2))
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(ObjectFilter::permanent().you_control().other()),
            vec![],
            pump_team(1, 0),
        )
        .with_text("Whenever you sacrifice another permanent, creatures you control get +1/+0 until end of turn."),
    )
}
