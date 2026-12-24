use crate::helpers::*;
use crate::ids::XENAGOS_THE_REVELER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, ManaProduce, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::ManaType::{Green, Red};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Xenagos, the Reveler: +1: Add X mana in any combination of {R} and/or {G}, where X is the number of creatures you control.
// 0: Create a 2/2 red and green Satyr creature token with haste.
// −6: Exile the top seven cards of your library. You may put any number of creature and/or land cards from among them onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        XENAGOS_THE_REVELER,
        "Xenagos, the Reveler",
        "{2}{R}{G}",
        "Xenagos",
        3,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::ProduceMana {
                mana: ManaProduce::AnyCombination {
                    count: count(creatures_you_control()),
                    options: vec![Red, Green],
                    colors_of: None,
                },
                restriction: None,
                rider: None,
                persistent: false,
            },
        )
        .with_text("+1: Add X mana in any combination of {R} and/or {G}, where X is the number of creatures you control."),
    )
    .with_ability(
        Ability::loyalty(
            0,
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("ths", token_ids::SATYR_2_2_RED_GREEN), 1).named("created"),
                // The token has haste for as long as it exists (611.2a).
                gains_keyword_indefinitely(Objects::named("created"), Keyword::Haste),
            ]),
        )
        .with_text("0: Create a 2/2 red and green Satyr creature token with haste."),
    )
    .with_ability(
        Ability::loyalty(
            -6,
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(7)),
                }).named("exiled"),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Those(Objects::named("exiled")),
                    filter: ObjectFilter::in_zone(FilterZone::Any)
                        .any_type(&[CardType::Creature, CardType::Land]),
                    min: 0,
                    max: 7,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
        .with_text("−6: Exile the top seven cards of your library. You may put any number of creature and/or land cards from among them onto the battlefield."),
    )
}
