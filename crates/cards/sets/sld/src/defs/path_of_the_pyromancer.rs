use crate::helpers::*;
use crate::ids::PATH_OF_THE_PYROMANCER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Path of the Pyromancer: Discard all the cards in your hand. Add {R} for each card discarded this way, then draw that many cards plus one.
// Will of the Planeswalkers — Starting with you, each player votes for planeswalk or chaos. If planeswalk gets more votes, planeswalk. If chaos gets more votes or the vote is tied, chaos ensues.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PATH_OF_THE_PYROMANCER, "Path of the Pyromancer", "{4}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Discard {
                player: PlayerRef::Controller,
                count: None,
            }
            .named("discarded"),
            Effect::produce(ManaProduce::ChoiceCounted {
                options: vec![ManaType::Red],
                count: Amount::named("discarded"),
            }),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Plus(Box::new(Amount::named("discarded")), 1),
            },
            will_of_the_planeswalkers(),
        ]),
    )
}
