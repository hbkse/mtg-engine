use crate::helpers::*;
use crate::ids::GRUUL_RAGEBEAST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gruul Ragebeast: Whenever this creature or another creature you control enters, that creature fights target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRUUL_RAGEBEAST, "Gruul Ragebeast", "{5}{R}{G}", &["Beast"], 6, 6)
        .with_ability(
            Ability::triggered(
                // This creature is itself a creature you control entering.
                Trigger::enters(this_or(creatures_you_control())),
                vec![TargetSpec::object(opponents_creature())],
                Effect::Fight {
                    a: Objects::Triggering,
                    b: Objects::Target(0),
                },
            )
            .with_text("Whenever this creature or another creature you control enters, that creature fights target creature an opponent controls."),
        )
}
