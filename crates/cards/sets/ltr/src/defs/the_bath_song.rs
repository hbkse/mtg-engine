use crate::helpers::*;
use crate::ids::THE_BATH_SONG;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Bath Song: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II — Draw two cards, then discard a card.
// III — Shuffle any number of target cards from your graveyard into your library. Add {U}{U}.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_BATH_SONG, "The Bath Song", "{3}{U}")
        .with_ability(
            Ability::chapter(
                &[1, 2],
                vec![],
                Effect::seq(vec![Effect::draw(2), discard(1)]),
            )
            .with_text("I, II — Draw two cards, then discard a card."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![
                    TargetSpec::object(ObjectFilter::card_in_graveyard().you_control())
                        .any_number(),
                ],
                Effect::seq(vec![
                    // Rule 701.24: shuffled even when no card was chosen.
                    Effect::PutIntoLibrary {
                        what: Objects::EachTarget,
                        position: LibraryPosition::Shuffled,
                    },
                    Effect::produce(ManaProduce::Fixed(vec![ManaType::Blue, ManaType::Blue])),
                ]),
            )
            .with_text("III — Shuffle any number of target cards from your graveyard into your library. Add {U}{U}."),
        )
}
