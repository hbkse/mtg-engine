use crate::ids::CRACKLING_CLUB;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Crackling Club: Enchant creature
// Enchanted creature gets +1/+0.
// Sacrifice this Aura: It deals 1 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CRACKLING_CLUB,
        "Crackling Club",
        "{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::damage(1, 0),
        )
        .with_text("Sacrifice this Aura: It deals 1 damage to target creature."),
    )
}
