use crate::helpers::*;
use crate::ids::SPHERE_OF_SAFETY;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Sphere of Safety: Creatures can't attack you or planeswalkers you control unless their controller pays {X} for each of those creatures, where X is the number of enchantments you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SPHERE_OF_SAFETY, "Sphere of Safety", "{4}{W}")
        // Rules 508.1d / 508.1h / 107.3c: X counted as attackers are
        // declared.
        .with_ability(Ability::Static(
            StaticAbility::cost_to_attack(ObjectFilter::creature(), Who::You, cost("{X}"))
                .or_planeswalkers()
                .with_x_is(count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Enchantment)
                        .you_control(),
                )),
        ))
}
