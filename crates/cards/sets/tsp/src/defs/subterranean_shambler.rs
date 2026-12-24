use crate::ids::SUBTERRANEAN_SHAMBLER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Subterranean Shambler: Echo {3}{R} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// When this creature enters or leaves the battlefield, it deals 1 damage to each creature without flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUBTERRANEAN_SHAMBLER,
        "Subterranean Shambler",
        "{3}{R}",
        &["Elemental"],
        2,
        3,
    )
    .with_ability(Ability::echo("{3}{R}"))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_leaves()]),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().without_keyword(Keyword::Flying)),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("When this creature enters or leaves the battlefield, it deals 1 damage to each creature without flying."),
    )
}
