use crate::helpers::*;
use crate::ids::GOBLIN_FIRELEAPER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Goblin Fireleaper: {1}{R}: This creature gets +1/+0 until end of turn.
// When this creature dies, it deals damage equal to its power to target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOBLIN_FIRELEAPER, "Goblin Fireleaper", "{1}{R}", &["Goblin", "Warrior"], 1, 1)
    .with_ability(
        Ability::activated(vec![mana("{1}{R}")], vec![], Effect::pump_self(1, 0)).with_text("{1}{R}: This creature gets +1/+0 until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(opponents_creature())],
            // Its power as it last existed on the battlefield.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("When this creature dies, it deals damage equal to its power to target creature an opponent controls."),
    )
}
