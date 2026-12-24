use crate::ids::POWER_OF_FIRE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Power of Fire: Enchant creature
// Enchanted creature has "{T}: This creature deals 1 damage to any target."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        POWER_OF_FIRE,
        "Power of Fire",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text("{T}: This creature deals 1 damage to any target."),
        ),
    }))
}
