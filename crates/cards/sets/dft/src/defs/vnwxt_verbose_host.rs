use crate::ids::VNWXT_VERBOSE_HOST;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;

// Vnwxt, Verbose Host: Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// You have no maximum hand size.
// Max speed — If you would draw a card, draw two cards instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VNWXT_VERBOSE_HOST,
        "Vnwxt, Verbose Host",
        "{1}{U}",
        &["Homunculus"],
        0,
        4,
    )
    .legendary()
    .with_ability(Ability::start_your_engines())
    .with_ability(Ability::Static(StaticAbility::NoMaximumHandSize))
    // Rule 614.11: a replacement of a draw.
    .with_ability(Ability::max_speed(Ability::Static(
        StaticAbility::Replace {
            event: ProposedEvent::Draw {
                who: Who::You,
                condition: None,
                already_drawn: 0,
            },
            instead: Instead::Double,
        },
    )))
}
