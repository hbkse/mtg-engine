use crate::ids::GUIDED_PASSAGE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Guided Passage: Reveal the cards in your library. An opponent chooses from among them a creature card, a land card, and a noncreature, nonland card. You put the chosen cards into your hand. Then shuffle.
pub fn card() -> CardDefinition {
    let library = || ObjectFilter::card_in_library().you_own();
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::sorcery(GUIDED_PASSAGE, "Guided Passage", "{G}{U}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Reveal(Objects::Matching(library())),
            // Rule 102.2: in a two-player game, "an opponent" is the other
            // player. A kind with no card is skipped (ruling).
            Effect::choose_one_of_each(
                PlayerRef::EachOpponent,
                library(),
                vec![
                    any().with_type(CardType::Creature),
                    any().with_type(CardType::Land),
                    any().not_type(CardType::Creature).not_type(CardType::Land),
                ],
            )
            .named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
            Effect::Shuffle {
                player: PlayerRef::Controller,
            },
        ]),
    )
}
