use crate::helpers::*;
use crate::ids::NIMBUS_MAZE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Nimbus Maze: {T}: Add {C}.
// {T}: Add {W}. Activate only if you control an Island.
// {T}: Add {U}. Activate only if you control a Plains.
pub fn card() -> CardDefinition {
    let conditional = |mana: ManaType, subtype: &str| {
        Ability::Activated(ActivatedAbility {
            mana_ability: true,
            condition: Some(you_control_one(
                ObjectFilter::permanent().you_control().subtype(subtype),
            )),
            ..ActivatedAbility::new(vec![Cost::Tap], vec![], Effect::add_mana(mana))
        })
    };
    CardDefinition::land(NIMBUS_MAZE, "Nimbus Maze")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(conditional(ManaType::White, "Island"))
        .with_ability(conditional(ManaType::Blue, "Plains"))
}
