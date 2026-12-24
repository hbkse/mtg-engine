use crate::helpers::*;
use crate::ids::STONEHEWER_GIANT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Stonehewer Giant: Vigilance
// {1}{W}, {T}: Search your library for an Equipment card, put it onto the battlefield, attach it to a creature you control, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONEHEWER_GIANT,
        "Stonehewer Giant",
        "{3}{W}{W}",
        &["Giant", "Warrior"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::search_library(
                    ObjectFilter::card_in_library().subtype("Equipment"),
                    1,
                    CardDestination::Battlefield,
                ).named("found"),
                // The creature is chosen as this resolves; no target.
                Effect::choose_objects(PlayerRef::Controller, creatures_you_control(), 1).named("chosen"),
                Effect::Attach {
                    what: Objects::named("found"),
                    to: Objects::named("chosen"),
                },
            ]),
        )
        .with_text("{1}{W}, {T}: Search your library for an Equipment card, put it onto the battlefield, attach it to a creature you control, then shuffle."),
    )
}
