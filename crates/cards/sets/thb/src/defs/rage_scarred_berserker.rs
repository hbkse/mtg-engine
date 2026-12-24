use crate::helpers::*;
use crate::ids::RAGE_SCARRED_BERSERKER;
use mtg_engine_core::ability::{Ability, Keyword::Indestructible, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Rage-Scarred Berserker: When this creature enters, target creature you control gets +1/+0 and gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAGE_SCARRED_BERSERKER,
        "Rage-Scarred Berserker",
        "{4}{B}",
        &["Minotaur", "Berserker"],
        5,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![
                Effect::pump(0, 1, 0),
                Effect::gain_keyword(Objects::Target(0), Indestructible),
            ]),
        )
        .with_text("When this creature enters, target creature you control gets +1/+0 and gains indestructible until end of turn."),
    )
}
