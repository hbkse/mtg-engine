use crate::helpers::*;
use crate::ids::KUMENA_TYRANT_OF_ORAZCA;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Kumena, Tyrant of Orazca: Tap another untapped Merfolk you control: Kumena can't be blocked this turn.
// Tap three untapped Merfolk you control: Draw a card.
// Tap five untapped Merfolk you control: Put a +1/+1 counter on each Merfolk you control.
pub fn card() -> CardDefinition {
    let merfolk = || ObjectFilter::permanent().subtype("Merfolk").you_control();
    CardDefinition::creature(
        KUMENA_TYRANT_OF_ORAZCA,
        "Kumena, Tyrant of Orazca",
        "{1}{G}{U}",
        &["Merfolk", "Shaman"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(merfolk().other().tapped(false), 1)],
            vec![],
            Effect::restrict(Objects::This, Restriction::CantBeBlocked),
        )
        .with_text("Tap another untapped Merfolk you control: Kumena can't be blocked this turn."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(merfolk().tapped(false), 3)],
            vec![],
            Effect::draw(1),
        )
        .with_text("Tap three untapped Merfolk you control: Draw a card."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(merfolk().tapped(false), 5)],
            vec![],
            plus_one_counter_on(Objects::Matching(merfolk())),
        )
        .with_text("Tap five untapped Merfolk you control: Put a +1/+1 counter on each Merfolk you control."),
    )
}
