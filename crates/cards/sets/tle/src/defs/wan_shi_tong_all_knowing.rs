use crate::helpers::*;
use crate::ids::WAN_SHI_TONG_ALL_KNOWING;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Wan Shi Tong, All-Knowing: Flying
// When Wan Shi Tong enters, target nonland permanent's owner puts it into their library second from the top or on the bottom.
// Whenever one or more cards are put into a library from anywhere, create two 1/1 colorless Spirit creature tokens with "This token can't block or be blocked by non-Spirit creatures."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAN_SHI_TONG_ALL_KNOWING,
        "Wan Shi Tong, All-Knowing",
        "{3}{U}{U}",
        &["Bird", "Spirit"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(nonland_permanent())],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::OwnerChoosesNthFromTopOrBottom(2),
            },
        )
        .with_text("When Wan Shi Tong enters, target nonland permanent's owner puts it into their library second from the top or on the bottom."),
    )
    .with_ability(
        Ability::triggered(
            // Rule 111.6: a token isn't a card.
            Trigger::OneOrMore(
                EventFilter::new(EventKind::ZoneChange)
                    .to(FilterZone::Library)
                    .object(ObjectFilter::in_zone(FilterZone::Any).token(false)),
            ),
            vec![],
            Effect::create_tokens(
                token("tla", token_ids::SPIRIT_1_1_COLORLESS_THIS_TOKEN_CANT_BLOCK),
                2,
            ),
        )
        .with_text("Whenever one or more cards are put into a library from anywhere, create two 1/1 colorless Spirit creature tokens with \"This token can't block or be blocked by non-Spirit creatures.\""),
    )
}
