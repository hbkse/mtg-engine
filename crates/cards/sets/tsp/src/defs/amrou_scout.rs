use crate::helpers::*;
use crate::ids::AMROU_SCOUT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Amrou Scout: {4}, {T}: Search your library for a Rebel permanent card with mana value 3 or less, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AMROU_SCOUT, "Amrou Scout", "{1}{W}", &["Kithkin", "Rebel", "Scout"], 2, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap],
                vec![],
                Effect::search_library(
                    permanent_card(FilterZone::Library)
                        .subtype("Rebel")
                        .max_mana_value(3),
                    1,
                    CardDestination::Battlefield,
                ),
            )
            .with_text("{4}, {T}: Search your library for a Rebel permanent card with mana value 3 or less, put it onto the battlefield, then shuffle."),
        )
}
