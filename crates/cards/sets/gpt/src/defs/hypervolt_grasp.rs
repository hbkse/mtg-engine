use crate::helpers::*;
use crate::ids::HYPERVOLT_GRASP;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hypervolt Grasp: Enchant creature
// Enchanted creature has "{T}: This creature deals 1 damage to any target."
// {1}{U}: Return this Aura to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        HYPERVOLT_GRASP,
        "Hypervolt Grasp",
        "{2}{R}",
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
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}")],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("{1}{U}: Return this Aura to its owner's hand."),
    )
}
