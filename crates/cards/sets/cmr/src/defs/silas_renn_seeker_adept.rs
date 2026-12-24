use crate::ids::SILAS_RENN_SEEKER_ADEPT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayUntil};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Silas Renn, Seeker Adept: Deathtouch
// Whenever Silas Renn deals combat damage to a player, choose target artifact card in your graveyard. You may cast that card this turn.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILAS_RENN_SEEKER_ADEPT,
        "Silas Renn, Seeker Adept",
        "{1}{U}{B}",
        &["Human"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_keywords(&[Keyword::Deathtouch, Keyword::Partner])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Artifact),
            )],
            Effect::MayPlay {
                what: Objects::Target(0),
                choose: None,
                until: PlayUntil::EndOfTurn,
                free: false,
                cast_only: true,
                terms: Default::default(),
            },
        )
        .with_text(
            "Whenever Silas Renn deals combat damage to a player, choose target artifact card in your graveyard. You may cast that card this turn.",
        ),
    )
}
