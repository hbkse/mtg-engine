use crate::helpers::*;
use crate::ids::SAIL_INTO_THE_WEST;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Sail into the West: Will of the council — Starting with you, each player votes for return or embark. If return gets more votes, each player returns up to two cards from their graveyard to their hand, then you exile Sail into the West. If embark gets more votes or the vote is tied, each player may discard their hand and draw seven cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SAIL_INTO_THE_WEST, "Sail into the West", "{2}{G}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::vote(&["return", "embark"]),
            Effect::if_else(
                Condition::more_votes(0, 1),
                Effect::seq(vec![
                    // Rule 101.4: each player chooses in turn order, then the cards are
                    // returned together.
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachPlayer,
                        effect: Box::new(Effect::ChooseObjects {
                            chooser: PlayerRef::ThatPlayer,
                            filter: ObjectFilter::card_in_graveyard()
                                .owned_by(ControllerFilter::ThatPlayer),
                            count: Amount::Fixed(2),
                            add_to_chosen: true,
                            per_type: false,
                            up_to: true,
                            together: vec![],
                        }),
                    }
                    .named("chosen"),
                    Effect::ReturnToHand(Objects::named("chosen")),
                    Effect::exile(Objects::This),
                ]),
                Effect::EachPlayerMay {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::seq(vec![
                        Effect::Discard {
                            player: PlayerRef::EachWhoDoes,
                            count: None,
                        },
                        Effect::DrawCards {
                            player: PlayerRef::EachWhoDoes,
                            count: Amount::Fixed(7),
                        },
                    ])),
                },
            ),
        ]),
    )
}
