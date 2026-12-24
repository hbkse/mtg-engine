use crate::helpers::*;
use crate::ids::SPIKESHOT_GOBLIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::TargetSpec;

// Spikeshot Goblin: {R}, {T}: This creature deals damage equal to its power to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIKESHOT_GOBLIN,
        "Spikeshot Goblin",
        "{2}{R}",
        &["Goblin", "Shaman"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap],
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
        .with_text("{R}, {T}: This creature deals damage equal to its power to any target."),
    )
}
