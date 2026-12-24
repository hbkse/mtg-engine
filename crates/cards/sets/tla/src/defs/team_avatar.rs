use crate::helpers::{count, creatures_you_control, mana};
use crate::ids::TEAM_AVATAR;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Team Avatar: Whenever a creature you control attacks alone, it gets +X/+X until end of turn, where X is the number of creatures you control.
// {2}{W}, Discard this card: It deals damage equal to the number of creatures you control to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TEAM_AVATAR, "Team Avatar", "{2}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::attacks_alone(creatures_you_control()),
                vec![],
                // Rule 608.2h: X is counted as the ability resolves.
                Effect::Pump {
                    what: Objects::Triggering,
                    power: count(creatures_you_control()),
                    toughness: count(creatures_you_control()),
                },
            )
            .with_text("Whenever a creature you control attacks alone, it gets +X/+X until end of turn, where X is the number of creatures you control."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}{W}"), Cost::DiscardThis],
                vec![TargetSpec::creature()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: count(creatures_you_control()),
                },
            )
            .with_text("{2}{W}, Discard this card: It deals damage equal to the number of creatures you control to target creature."),
        )
}
