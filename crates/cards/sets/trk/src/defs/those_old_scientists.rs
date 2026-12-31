use crate::helpers::*;
use crate::ids::THOSE_OLD_SCIENTISTS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Those Old Scientists: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Draw two cards, then discard two cards.
// II — Return up to one target artifact, instant, or sorcery card from your graveyard to your hand.
// III — Choose up to two target cards in graveyards. The owners of those cards shuffle them into their libraries.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THOSE_OLD_SCIENTISTS, "Those Old Scientists", "{2}{U}")
        .with_ability(
            Ability::chapter(&[1], vec![], draw_then_discard(2, 2))
                .with_text("I — Draw two cards, then discard two cards."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().you_control().any_type(&[
                        CardType::Artifact,
                        CardType::Instant,
                        CardType::Sorcery,
                    ]),
                )
                .optional()],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("II — Return up to one target artifact, instant, or sorcery card from your graveyard to your hand."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).up_to(Amount::Fixed(2))],
                // Rule 701.24a: each owner shuffles their library.
                Effect::PutIntoLibrary {
                    what: Objects::EachTarget,
                    position: LibraryPosition::Shuffled,
                },
            )
            .with_text("III — Choose up to two target cards in graveyards. The owners of those cards shuffle them into their libraries."),
        )
}
