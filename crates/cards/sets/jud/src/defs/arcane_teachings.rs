use crate::ids::ARCANE_TEACHINGS;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Arcane Teachings: Enchant creature (Target a creature as you cast this. This card enters attached to that creature.)
// Enchanted creature gets +2/+2 and has "{T}: This creature deals 1 damage to any target."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ARCANE_TEACHINGS,
        "Arcane Teachings",
        "{2}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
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
