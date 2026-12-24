use crate::helpers::*;
use crate::ids::PENTAGRAM_OF_THE_AGES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Pentagram of the Ages: {4}, {T}: The next time a source of your choice would deal damage to you this turn, prevent that damage.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PENTAGRAM_OF_THE_AGES, "Pentagram of the Ages", "{4}").with_ability(
        Ability::activated(
            vec![mana("{4}"), Cost::Tap],
            vec![],
            Effect::prevent_next_from_chosen_source(ObjectFilter::permanent(), None),
        )
        .with_text("{4}, {T}: The next time a source of your choice would deal damage to you this turn, prevent that damage."),
    )
}
