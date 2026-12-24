use crate::helpers::*;
use crate::ids::COMPULSORY_REST;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Compulsory Rest: Enchant creature
// Enchanted creature can't attack or block.
// Enchanted creature has "{2}, Sacrifice this creature: You gain 2 life."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        COMPULSORY_REST,
        "Compulsory Rest",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![mana("{2}"), Cost::SacrificeThis],
                vec![],
                Effect::gain_life(2),
            )
            .with_text("{2}, Sacrifice this creature: You gain 2 life."),
        ),
    }))
}
