use crate::helpers::*;
use crate::ids::STADIUM_HEADLINER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Stadium Headliner: Mobilize 1 (Whenever this creature attacks, create a tapped and attacking 1/1 red Warrior creature token. Sacrifice it at the beginning of the next end step.)
// {1}{R}, Sacrifice this creature: It deals damage equal to the number of creatures you control to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STADIUM_HEADLINER,
        "Stadium Headliner",
        "{R}",
        &["Goblin", "Warrior"],
        1,
        1,
    )
    .with_ability(Ability::mobilize(1))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}"), Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            // Rule 608.2h: the number is counted as this resolves, after the
            // sacrifice; the source is this creature as it last existed.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(creatures_you_control()),
            },
        )
        .with_text("{1}{R}, Sacrifice this creature: It deals damage equal to the number of creatures you control to target creature."),
    )
}
