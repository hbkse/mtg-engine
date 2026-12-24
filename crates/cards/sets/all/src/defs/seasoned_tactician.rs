use crate::helpers::*;
use crate::ids::SEASONED_TACTICIAN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Seasoned Tactician: {3}, Exile the top four cards of your library: The next time a source of your choice would deal damage to you this turn, prevent that damage.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEASONED_TACTICIAN,
        "Seasoned Tactician",
        "{2}{W}",
        &["Human", "Advisor"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::ExileTopOfLibrary(4)],
            vec![],
            Effect::prevent_next_from_chosen_source(ObjectFilter::permanent(), None),
        )
        .with_text("{3}, Exile the top four cards of your library: The next time a source of your choice would deal damage to you this turn, prevent that damage."),
    )
}
