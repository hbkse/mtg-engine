use crate::helpers::*;
use crate::ids::BOLGS_COMPANY;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Bolg's Company: This creature has haste as long as you control another Goblin.
// {T}, Sacrifice another Goblin: Add {B}{R}.
pub fn card() -> CardDefinition {
    let another_goblin = ObjectFilter::permanent().subtype("Goblin").other();
    CardDefinition::creature(
        BOLGS_COMPANY,
        "Bolg's Company",
        "{B}{R}",
        &["Goblin", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::as_long_as(
        control_at_least(another_goblin.clone(), 1),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Haste)),
        },
    ))
    .with_ability(mana_ability(
        vec![
            Cost::Tap,
            Cost::SacrificeMatching(another_goblin.you_control()),
        ],
        Effect::produce(ManaProduce::Fixed(vec![ManaType::Black, ManaType::Red])),
    ))
}
