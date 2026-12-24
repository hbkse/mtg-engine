use crate::helpers::*;
use crate::ids::SUDDEN_SALVATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Sudden Salvation: Choose up to three target permanent cards in graveyards that were put there from the battlefield this turn. Return them to the battlefield tapped under their owners' control. You draw a card for each opponent who controls one or more of those permanents.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUDDEN_SALVATION, "Sudden Salvation", "{2}{W}{W}").spell(
        vec![
            TargetSpec::object(
                permanent_card(FilterZone::Graveyard)
                    .put_into_graveyard_from_battlefield_this_turn(),
            )
            .up_to(Amount::Fixed(3)),
        ],
        Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::EachTarget,
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: true,
                counters: vec![],
            }
            .named("returned"),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::CountPlayers {
                    players: PlayerRef::EachOpponent,
                    condition: Box::new(one_exists(
                        ObjectFilter::permanent()
                            .controlled_by_that_player()
                            .among(Objects::named("returned")),
                    )),
                },
            },
        ]),
    )
}
