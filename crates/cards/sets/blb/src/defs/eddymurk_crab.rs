use crate::helpers::*;
use crate::ids::EDDYMURK_CRAB;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Eddymurk Crab: Flash
// This spell costs {1} less to cast for each instant and sorcery card in your graveyard.
// This creature enters tapped if it's not your turn.
// When this creature enters, tap up to two target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EDDYMURK_CRAB,
        "Eddymurk Crab",
        "{5}{U}{U}",
        &["Elemental", "Crab"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::CostsLess {
        amount: 1,
        per: Some(instant_or_sorcery_in_your_graveyard()),
        condition: None,
    })
    .with_ability(enters_tapped_unless(Condition::YourTurn))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::Tap(Objects::EachTarget),
        )
        .with_text("When this creature enters, tap up to two target creatures."),
    )
}
