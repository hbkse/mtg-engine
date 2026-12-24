use crate::helpers::*;
use crate::ids::NORIKA_YAMAZAKI_THE_POET;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayTerms, PlayUntil};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Norika Yamazaki, the Poet: Vigilance
// Whenever a Samurai or Warrior you control attacks alone, you may cast target enchantment card from your graveyard this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NORIKA_YAMAZAKI_THE_POET,
        "Norika Yamazaki, the Poet",
        "{2}{W}",
        &["Human", "Samurai"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::attacks_alone(samurai_or_warrior_you_control()),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Enchantment)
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
        .with_text("Whenever a Samurai or Warrior you control attacks alone, you may cast target enchantment card from your graveyard this turn."),
    )
}
