use crate::helpers::*;
use crate::ids::TOXIC_SCORPION;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Toxic Scorpion: Deathtouch
// When this creature enters, another target creature you control gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TOXIC_SCORPION, "Toxic Scorpion", "{1}{G}", &["Scorpion"], 1, 1)
        .with_keywords(&[Keyword::Deathtouch])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(creatures_you_control().other())],
                Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
            )
            .with_text("When this creature enters, another target creature you control gains deathtouch until end of turn."),
        )
}
