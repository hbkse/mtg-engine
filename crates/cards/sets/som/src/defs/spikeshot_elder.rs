use crate::helpers::*;
use crate::ids::SPIKESHOT_ELDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Spikeshot Elder: {1}{R}{R}: This creature deals damage equal to its power to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIKESHOT_ELDER,
        "Spikeshot Elder",
        "{R}",
        &["Goblin", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}{R}")],
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("{1}{R}{R}: This creature deals damage equal to its power to any target."),
    )
}
