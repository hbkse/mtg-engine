use crate::helpers::*;
use crate::ids::BROTHERS_OF_FIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Brothers of Fire: {1}{R}{R}: This creature deals 1 damage to any target and 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BROTHERS_OF_FIRE,
        "Brothers of Fire",
        "{1}{R}{R}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}{R}")],
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Target(0),
                    DamageTo::Players(PlayerRef::Controller),
                ]),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("{1}{R}{R}: This creature deals 1 damage to any target and 1 damage to you."),
    )
}
