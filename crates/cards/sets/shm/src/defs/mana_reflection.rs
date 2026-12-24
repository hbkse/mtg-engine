use crate::ids::MANA_REFLECTION;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Mana Reflection: If you tap a permanent for mana, it produces twice as much of that mana instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MANA_REFLECTION, "Mana Reflection", "{4}{G}{G}").with_ability(
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::tapped_for_mana(ObjectFilter::permanent().you_control()),
            instead: Instead::Double,
        }),
    )
}
