use crate::ids::FATEFUL_TEMPEST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;

// Fateful Tempest: Council's dilemma — Starting with you, each player votes for past or present. You mill a card for each past vote, then Fateful Tempest deals damage to each opponent equal to the total mana value of cards milled this way. Exile the top card of your library for each present vote. Until the end of your next turn, you may play the exiled cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FATEFUL_TEMPEST, "Fateful Tempest", "{2}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::vote(&["past", "present"]),
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::votes(0),
            }
            .named("milled"),
            Effect::DealDamage {
                amount: Amount::Aggregate {
                    over: Objects::named("milled"),
                    what: Aggregate::TotalManaValue,
                },
                to: DamageTo::Players(PlayerRef::EachOpponent),
                from: Objects::This,
            },
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::votes(1)),
            })
            .named("exiled"),
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until: PlayUntil::EndOfYourNextTurn,
                free: false,
                cast_only: false,
                terms: Default::default(),
            },
        ]),
    )
}
