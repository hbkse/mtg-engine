use crate::helpers::*;
use crate::ids::VAMPIRISM;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Vampirism: Enchant creature
// When this Aura enters, draw a card at the beginning of the next turn's upkeep.
// Enchanted creature gets +1/+1 for each other creature you control.
// Other creatures you control get -1/-1.
pub fn card() -> CardDefinition {
    let others = || creatures_you_control().except(ObjectFilter::attached());
    CardDefinition::aura(VAMPIRISM, "Vampirism", "{1}{B}", ObjectFilter::creature())
        .with_ability(
            Ability::triggered(Trigger::this_enters(), vec![], draw_next_upkeep()).with_text(
                "When this Aura enters, draw a card at the beginning of the next turn's upkeep.",
            ),
        )
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: count(others()),
            toughness: count(others()),
        }))
        .with_ability(Ability::anthem(others(), -1, -1))
}
