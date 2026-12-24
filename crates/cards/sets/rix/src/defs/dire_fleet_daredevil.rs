use crate::ids::DIRE_FLEET_DAREDEVIL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayTerms, PlayUntil};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dire Fleet Daredevil: First strike
// When this creature enters, exile target instant or sorcery card from an opponent's graveyard. You may cast it this turn, and mana of any type can be spent to cast that spell. If that spell would be put into a graveyard, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIRE_FLEET_DAREDEVIL,
        "Dire Fleet Daredevil",
        "{1}{R}",
        &["Human", "Pirate"],
        2,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .any_type(&[CardType::Instant, CardType::Sorcery])
                    .opponent_controls(),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: true,
                    terms: PlayTerms {
                        any_mana: true,
                        exiled_instead_of_graveyard: true,
                        ..Default::default()
                    },
                },
            ]),
        )
        .with_text("When this creature enters, exile target instant or sorcery card from an opponent's graveyard. You may cast it this turn, and mana of any type can be spent to cast that spell. If that spell would be put into a graveyard, exile it instead."),
    )
}
