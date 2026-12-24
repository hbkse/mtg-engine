use crate::ids::MORKRUT_BANSHEE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Morkrut Banshee: Morbid — When this creature enters, if a creature died this turn, target creature gets -4/-4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MORKRUT_BANSHEE, "Morkrut Banshee", "{3}{B}{B}", &["Spirit"], 4, 4)
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::creature_died_this_turn(),
                vec![TargetSpec::creature()],
                Effect::pump(0, -4, -4),
            )
            .with_text("Morbid — When this creature enters, if a creature died this turn, target creature gets -4/-4 until end of turn."),
        )
}
