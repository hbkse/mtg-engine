use crate::helpers::*;
use crate::ids::BLOOMING_STINGER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Blooming Stinger: Deathtouch
// When this creature enters, another target creature you control gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOOMING_STINGER,
        "Blooming Stinger",
        "{1}{G}",
        &["Plant", "Scorpion"],
        2,
        2,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::gain_keyword(Objects::Target(0), Deathtouch),
        )
        .with_text(
            "When this creature enters, another target creature you control gains deathtouch until end of turn.",
        ),
    )
}
