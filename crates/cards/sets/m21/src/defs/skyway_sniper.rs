use crate::helpers::*;
use crate::ids::SKYWAY_SNIPER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Skyway Sniper: Reach (This creature can block creatures with flying.)
// {2}{G}: This creature deals 1 damage to target creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYWAY_SNIPER,
        "Skyway Sniper",
        "{G}",
        &["Elf", "Archer"],
        1,
        2,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Flying),
            )],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("{2}{G}: This creature deals 1 damage to target creature with flying."),
    )
}
