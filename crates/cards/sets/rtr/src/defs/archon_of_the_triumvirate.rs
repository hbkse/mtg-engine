use crate::helpers::*;
use crate::ids::ARCHON_OF_THE_TRIUMVIRATE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Archon of the Triumvirate: Flying
// Whenever this creature attacks, detain up to two target nonland permanents your opponents control. (Until your next turn, those permanents can't attack or block and their activated abilities can't be activated.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHON_OF_THE_TRIUMVIRATE,
        "Archon of the Triumvirate",
        "{5}{W}{U}",
        &["Archon"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(nonland_permanent().opponent_controls()).up_to(Amount::Fixed(2))],
            Effect::detain(Objects::EachTarget),
        )
        .with_text("Whenever this creature attacks, detain up to two target nonland permanents your opponents control."),
    )
}
