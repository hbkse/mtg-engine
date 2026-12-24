use crate::helpers::*;
use crate::ids::J_JONAH_JAMESON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// J. Jonah Jameson: When J. Jonah Jameson enters, suspect up to one target creature. (A suspected creature has menace and can't block.)
// Whenever a creature you control with menace attacks, create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        J_JONAH_JAMESON,
        "J. Jonah Jameson",
        "{2}{R}",
        &["Human", "Citizen"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().optional()],
            Effect::suspect(Objects::Target(0)),
        )
        .with_text("When J. Jonah Jameson enters, suspect up to one target creature. (A suspected creature has menace and can't block.)"),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(
                ObjectFilter::creature()
                    .you_control()
                    .with_keyword(Keyword::Menace),
            ),
            vec![],
            Effect::create_tokens(token("spm", token_ids::TREASURE), 1),
        )
        .with_text("Whenever a creature you control with menace attacks, create a Treasure token."),
    )
}
