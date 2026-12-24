use crate::helpers::*;
use crate::ids::RATHI_ASSASSIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Rathi Assassin: {1}{B}{B}, {T}: Destroy target tapped nonblack creature.
// {3}, {T}: Search your library for a Mercenary permanent card with mana value 3 or less, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RATHI_ASSASSIN, "Rathi Assassin", "{2}{B}{B}", &["Phyrexian", "Zombie", "Mercenary", "Assassin"], 2, 2)
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}{B}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .tapped(true)
                    .with(Predicate::Not(Box::new(Predicate::Color(vec![Color::Black])))),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{1}{B}{B}, {T}: Destroy target tapped nonblack creature."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![],
            Effect::search_library(
                permanent_card(FilterZone::Library)
                    .subtype("Mercenary")
                    .max_mana_value(3),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("{3}, {T}: Search your library for a Mercenary permanent card with mana value 3 or less, put it onto the battlefield, then shuffle."),
    )
}
