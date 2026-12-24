use crate::helpers::*;
use crate::ids::SILKLASH_SPIDER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Silklash Spider: Reach
// {X}{G}{G}: This creature deals X damage to each creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILKLASH_SPIDER,
        "Silklash Spider",
        "{3}{G}{G}",
        &["Spider"],
        2,
        7,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::activated(
            vec![mana("{X}{G}{G}")],
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().with_keyword(Flying)),
                amount: Amount::X,
            },
        )
        .with_text("{X}{G}{G}: This creature deals X damage to each creature with flying."),
    )
}
