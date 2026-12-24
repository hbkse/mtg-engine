use crate::helpers::*;
use crate::ids::HEIKO_YAMAZAKI_THE_GENERAL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayTerms, PlayUntil};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Heiko Yamazaki, the General: Trample
// Whenever a Samurai or Warrior you control attacks alone, you may cast target artifact card from your graveyard this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEIKO_YAMAZAKI_THE_GENERAL,
        "Heiko Yamazaki, the General",
        "{3}{R}",
        &["Human", "Samurai"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::attacks_alone(samurai_or_warrior_you_control()),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Artifact)
                    .you_control(),
            )],
            Effect::MayPlay {
                what: Objects::Target(0),
                choose: None,
                until: PlayUntil::EndOfTurn,
                free: false,
                cast_only: true,
                terms: PlayTerms::default(),
            },
        )
        .with_text("Whenever a Samurai or Warrior you control attacks alone, you may cast target artifact card from your graveyard this turn."),
    )
}
