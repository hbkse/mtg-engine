use crate::ids::WATERBENDING_LESSON;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};

// Waterbending Lesson: Draw three cards. Then discard a card unless you waterbend {2}. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}.)
pub fn card() -> CardDefinition {
    let discard_a_card = || Effect::Discard {
        player: PlayerRef::Controller,
        count: Some(Amount::Fixed(1)),
    };
    CardDefinition::sorcery(WATERBENDING_LESSON, "Waterbending Lesson", "{3}{U}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::draw(3),
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::waterbend("{2}"),
                    then: None,
                    otherwise: Some(Box::new(discard_a_card())),
                },
            ]),
        )
}
