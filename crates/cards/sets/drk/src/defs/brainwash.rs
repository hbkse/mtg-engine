use crate::ids::BRAINWASH;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Brainwash: Enchant creature
// Enchanted creature can't attack unless its controller pays {3}.
pub fn card() -> CardDefinition {
    CardDefinition::aura(BRAINWASH, "Brainwash", "{W}", ObjectFilter::creature()).with_ability(
        Ability::Static(
            StaticAbility::cost_to_attack(
                ObjectFilter::attached(),
                Who::Any,
                ManaCost::parse("{3}").unwrap(),
            )
            .or_planeswalkers(),
        ),
    )
}
