use crate::helpers::*;
use crate::ids::HAGI_MOB;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Hagi Mob: Boast — {1}{R}: This creature deals 1 damage to any target. (Activate only if this creature attacked this turn and only once each turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAGI_MOB,
        "Hagi Mob",
        "{4}{R}",
        &["Troll", "Berserker"],
        5,
        4,
    )
    .with_ability(
        Ability::boast(
            vec![mana("{1}{R}")],
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Boast — {1}{R}: This creature deals 1 damage to any target."),
    )
}
