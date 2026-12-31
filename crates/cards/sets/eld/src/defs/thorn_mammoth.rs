use crate::helpers::*;
use crate::ids::THORN_MAMMOTH;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Thorn Mammoth: Trample
// Whenever this creature or another creature you control enters, this creature fights up to one target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THORN_MAMMOTH, "Thorn Mammoth", "{5}{G}{G}", &["Elephant"], 6, 6)
        .with_keywords(&[Trample])
        .with_ability(
            Ability::triggered(
                Trigger::enters(this_or(creatures_you_control())),
                vec![TargetSpec::object(opponents_creature()).optional()],
                Effect::Fight {
                    a: Objects::This,
                    b: Objects::Target(0),
                },
            )
            .with_text("Whenever this creature or another creature you control enters, this creature fights up to one target creature you don't control."),
        )
}
