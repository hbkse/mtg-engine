use crate::ids::BREATH_OF_DREAMS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Breath of Dreams: Cumulative upkeep {U} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// Green creatures have "Cumulative upkeep {1}."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BREATH_OF_DREAMS, "Breath of Dreams", "{2}{U}{U}")
        .with_ability(Ability::cumulative_upkeep("{U}"))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::creature().color(Color::Green),
            ability: Box::new(Ability::cumulative_upkeep("{1}")),
        }))
}
