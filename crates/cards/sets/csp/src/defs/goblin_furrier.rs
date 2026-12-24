use crate::ids::GOBLIN_FURRIER;
use mtg_engine_core::ability::{Ability, PreventionAmount, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::target::ObjectFilter;

// Goblin Furrier: Prevent all damage that this creature would deal to snow creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_FURRIER,
        "Goblin Furrier",
        "{1}{R}",
        &["Goblin", "Warrior"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::creature().supertype(Supertype::Snow)),
        to_player: None,
        from: Some(ObjectFilter::attached_self()),
        amount: PreventionAmount::All,
        then: None,
    }))
}
