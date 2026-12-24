use crate::helpers::*;
use crate::ids::UTOPIA_VOW;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Utopia Vow: Enchant creature
// Enchanted creature can't attack or block.
// Enchanted creature has "{T}: Add one mana of any color."
pub fn card() -> CardDefinition {
    CardDefinition::aura(UTOPIA_VOW, "Utopia Vow", "{1}{G}", ObjectFilter::creature())
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantAttackOrBlock,
        }))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::tap_for_mana_of_choice(&all_colors())),
        }))
}
