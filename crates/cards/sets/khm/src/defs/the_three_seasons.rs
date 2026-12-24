use crate::helpers::*;
use crate::ids::THE_THREE_SEASONS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// The Three Seasons: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Mill three cards.
// II — Return up to two target snow permanent cards from your graveyard to your hand.
// III — Choose three cards in each graveyard. Their owners shuffle those cards into their libraries.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_THREE_SEASONS, "The Three Seasons", "{G}{U}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                },
            )
            .with_text("I — Mill three cards."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![TargetSpec::object(
                    permanent_card(mtg_engine_core::target::FilterZone::Graveyard)
                        .supertype(Supertype::Snow)
                        .you_control(),
                )
                .up_to(Amount::Fixed(2))],
                Effect::ReturnToHand(Objects::EachTarget),
            )
            .with_text("II — Return up to two target snow permanent cards from your graveyard to your hand."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::seq(vec![
                        Effect::choose_objects(
                            PlayerRef::Controller,
                            ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ThatPlayer),
                            3,
                        ).named("chosen"),
                        Effect::PutIntoLibrary {
                            what: Objects::named("chosen"),
                            position: LibraryPosition::Shuffled,
                        },
                    ])),
                },
            )
            .with_text("III — Choose three cards in each graveyard. Their owners shuffle those cards into their libraries."),
        )
}
