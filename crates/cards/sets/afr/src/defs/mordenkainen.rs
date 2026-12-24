use crate::helpers::*;
use crate::ids::MORDENKAINEN;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mordenkainen: +2: Draw two cards, then put a card from your hand on the bottom of your library.
// −2: Create a blue Dog Illusion creature token with "This token's power and toughness are each equal to twice the number of cards in your hand."
// −10: Exchange your hand and library, then shuffle. You get an emblem with "You have no maximum hand size."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        MORDENKAINEN,
        "Mordenkainen",
        "{4}{U}{U}",
        "Mordenkainen",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![],
            Effect::seq(vec![
                Effect::draw(2),
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_hand().you_control(),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }.named("chosen"),
                Effect::PutIntoLibrary {
                    what: Objects::named("chosen"),
                    position: LibraryPosition::Bottom,
                },
            ]),
        )
        .with_text("+2: Draw two cards, then put a card from your hand on the bottom of your library."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::create_tokens(token("afr", token_ids::DOG_ILLUSION), 1),
        )
        .with_text("−2: Create a blue Dog Illusion creature token with \"This token's power and toughness are each equal to twice the number of cards in your hand.\""),
    )
    .with_ability(
        Ability::loyalty(
            -10,
            vec![],
            Effect::seq(vec![
                Effect::exchange_zones(PlayerRef::Controller, FilterZone::Hand, FilterZone::Library),
                Effect::Shuffle {
                    player: PlayerRef::Controller,
                },
                Effect::CreateEmblem {
                    player: PlayerRef::Controller,
                    abilities: vec![Ability::Static(StaticAbility::NoMaximumHandSize)],
                },
            ]),
        )
        .with_text("−10: Exchange your hand and library, then shuffle. You get an emblem with \"You have no maximum hand size.\""),
    )
}
