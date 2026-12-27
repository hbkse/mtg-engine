use crate::ids::PETALS_OF_INSIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::LibraryPosition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;

// Petals of Insight: Look at the top three cards of your library. You may put those cards on the bottom of your library in any order. If you do, return Petals of Insight to its owner's hand. Otherwise, draw three cards.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(3)),
    };
    CardDefinition::sorcery(PETALS_OF_INSIGHT, "Petals of Insight", "{4}{U}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::LookAt {
                    what: top(),
                    player: PlayerRef::Controller,
                },
                Effect::ChoiceOf(vec![
                    Effect::seq(vec![
                        Effect::PutIntoLibrary {
                            what: top(),
                            position: LibraryPosition::BottomInAnyOrder,
                        },
                        // Rule 608.2n: it goes there as it resolves, never to the graveyard.
                        Effect::ReturnToHand(Objects::This),
                    ]).worded("Put those cards on the bottom of your library in any order and return Petals of Insight to its owner's hand"),
                    Effect::draw(3).worded("Draw three cards"),
                ]),
            ]),
        )
}
