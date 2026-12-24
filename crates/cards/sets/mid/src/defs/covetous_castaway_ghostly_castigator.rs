use crate::helpers::*;
use crate::ids::COVETOUS_CASTAWAY_GHOSTLY_CASTIGATOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Covetous Castaway: When this creature dies, mill three cards. (Put the top three cards of your library into your graveyard.)
// Disturb {3}{U}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
// // Ghostly Castigator: Flying
// When this creature enters, you may shuffle up to three target cards from your graveyard into your library.
// If Ghostly Castigator would be put into a graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COVETOUS_CASTAWAY_GHOSTLY_CASTIGATOR,
        "Covetous Castaway",
        "{1}{U}",
        &["Human"],
        1,
        3,
    )
    .with_ability(
        Ability::when_dies(Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Fixed(3),
        })
        .with_text("When this creature dies, mill three cards."),
    )
    .with_ability(Ability::disturb("{3}{U}{U}"))
    .with_back_face(
        CardDefinition::creature(
            COVETOUS_CASTAWAY_GHOSTLY_CASTIGATOR,
            "Ghostly Castigator",
            "",
            &["Spirit"],
            3,
            4,
        )
        .with_color_indicator(&[Color::Blue])
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard().you_own()).up_to(Amount::Fixed(3))],
                Effect::Optional {
                    effect: Box::new(Effect::PutIntoLibrary {
                        what: Objects::EachTarget,
                        position: LibraryPosition::Shuffled,
                    }),
                },
            )
            .with_text("When this creature enters, you may shuffle up to three target cards from your graveyard into your library."),
        )
        .with_ability(exile_instead_of_graveyard()),
    )
}
