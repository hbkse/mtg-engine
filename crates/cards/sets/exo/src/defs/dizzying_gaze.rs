use crate::helpers::*;
use crate::ids::DIZZYING_GAZE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dizzying Gaze: Enchant creature you control
// {R}: Enchanted creature deals 1 damage to target creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DIZZYING_GAZE,
        "Dizzying Gaze",
        "{R}",
        ObjectFilter::creature().you_control(),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            )],
            Effect::DealDamage {
                from: Objects::Attached,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("{R}: Enchanted creature deals 1 damage to target creature with flying."),
    )
}
