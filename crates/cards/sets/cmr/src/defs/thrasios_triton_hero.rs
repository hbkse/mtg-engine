use crate::helpers::*;
use crate::ids::THRASIOS_TRITON_HERO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Thrasios, Triton Hero: {4}: Scry 1, then reveal the top card of your library. If it's a land card, put it onto the battlefield tapped. Otherwise, draw a card.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        THRASIOS_TRITON_HERO,
        "Thrasios, Triton Hero",
        "{G}{U}",
        &["Merfolk", "Wizard"],
        1,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Partner])
    .with_ability(
        Ability::activated(
            vec![mana("{4}")],
            vec![],
            Effect::seq(vec![
                Effect::scry(1),
                Effect::Reveal(top()),
                Effect::if_else(
                    Condition::Matches {
                        what: top(),
                        filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                    },
                    Effect::PutOntoBattlefield {
                        what: top(),
                        owner_controls: false,
                        tapped: true,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                    Effect::draw(1),
                ),
            ]),
        )
        .with_text(
            "{4}: Scry 1, then reveal the top card of your library. If it's a land card, put it onto the battlefield tapped. Otherwise, draw a card.",
        ),
    )
}
