use crate::helpers::*;
use crate::ids::CATERAN_OVERLORD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Cateran Overlord: Sacrifice a creature: Regenerate this creature.
// {6}, {T}: Search your library for a Mercenary permanent card with mana value 6 or less, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CATERAN_OVERLORD, "Cateran Overlord", "{4}{B}{B}{B}", &["Horror", "Mercenary"], 7, 5)
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(ObjectFilter::creature().you_control())],
                vec![],
                Effect::regenerate(Objects::This),
            )
            .with_text("Sacrifice a creature: Regenerate this creature."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{6}"), Cost::Tap],
                vec![],
                Effect::search_library(
                    permanent_card(FilterZone::Library)
                        .subtype("Mercenary")
                        .max_mana_value(6),
                    1,
                    CardDestination::Battlefield,
                ),
            )
            .with_text("{6}, {T}: Search your library for a Mercenary permanent card with mana value 6 or less, put it onto the battlefield, then shuffle."),
        )
}
