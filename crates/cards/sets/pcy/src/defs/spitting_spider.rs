use crate::ids::SPITTING_SPIDER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Spitting Spider: Reach (This creature can block creatures with flying.)
// Sacrifice a land: This creature deals 1 damage to each creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPITTING_SPIDER,
        "Spitting Spider",
        "{3}{G}{G}",
        &["Spider"],
        3,
        5,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().with_keyword(Flying)),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Sacrifice a land: This creature deals 1 damage to each creature with flying."),
    )
}
