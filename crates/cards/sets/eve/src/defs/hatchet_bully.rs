use crate::helpers::*;
use crate::ids::HATCHET_BULLY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Hatchet Bully: {2}{R}, {T}, Put a -1/-1 counter on a creature you control: This creature deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HATCHET_BULLY,
        "Hatchet Bully",
        "{3}{R}",
        &["Goblin", "Warrior"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}"), Cost::Tap, Cost::Blight(1)],
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("{2}{R}, {T}, Put a -1/-1 counter on a creature you control: This creature deals 2 damage to any target."),
    )
}
