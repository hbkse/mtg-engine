use crate::helpers::*;
use crate::ids::JUNJI_THE_MIDNIGHT_SKY;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flying, Menace},
    Trigger,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Junji, the Midnight Sky: Flying, menace
// When Junji dies, choose one —
// • Each opponent discards two cards and loses 2 life.
// • Put target non-Dragon creature card from a graveyard onto the battlefield under your control. You lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JUNJI_THE_MIDNIGHT_SKY,
        "Junji, the Midnight Sky",
        "{3}{B}{B}",
        &["Dragon", "Spirit"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Flying, Menace])
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_dies(),
            None,
            vec![
                (
                    vec![],
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachOpponent,
                        effect: Box::new(Effect::seq(vec![
                            discard_for(2, PlayerRef::ThatPlayer),
                            lose(2, PlayerRef::ThatPlayer),
                        ])),
                    },
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard()
                            .with_type(CardType::Creature)
                            .not_subtype("Dragon"),
                    )],
                    Effect::seq(vec![
                        Effect::PutOntoBattlefield {
                            what: Objects::Target(0),
                            owner_controls: false,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        },
                        lose(2, PlayerRef::Controller),
                    ]),
                ),
            ],
            false,
        )
        .with_text("When Junji dies, choose one —\n• Each opponent discards two cards and loses 2 life.\n• Put target non-Dragon creature card from a graveyard onto the battlefield under your control. You lose 2 life."),
    )
}
