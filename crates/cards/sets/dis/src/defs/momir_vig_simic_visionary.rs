use crate::ids::MOMIR_VIG_SIMIC_VISIONARY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Momir Vig, Simic Visionary: Whenever you cast a green creature spell, you may search your library for a creature card, reveal it, then shuffle and put that card on top.
// Whenever you cast a blue creature spell, reveal the top card of your library. If it's a creature card, put that card into your hand.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        MOMIR_VIG_SIMIC_VISIONARY,
        "Momir Vig, Simic Visionary",
        "{3}{G}{U}",
        &["Elf", "Wizard"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(
                ObjectFilter::spell()
                    .with_type(CardType::Creature)
                    .color(Color::Green),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::search_library(
                    ObjectFilter::card_in_library().with_type(CardType::Creature),
                    1,
                    CardDestination::TopOfLibrary,
                )),
            },
        )
        .with_text("Whenever you cast a green creature spell, you may search your library for a creature card, reveal it, then shuffle and put that card on top."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(
                ObjectFilter::spell()
                    .with_type(CardType::Creature)
                    .color(Color::Blue),
            ),
            vec![],
            Effect::seq(vec![
                Effect::Reveal(top()),
                Effect::when(
                    Condition::Matches {
                        what: top(),
                        filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                    },
                    Effect::ReturnToHand(top()),
                ),
            ]),
        )
        .with_text("Whenever you cast a blue creature spell, reveal the top card of your library. If it's a creature card, put that card into your hand."),
    )
}
