use crate::ids::ITEM_SHOPKEEP;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Item Shopkeep: Whenever you attack, target attacking equipped creature gains menace until end of turn. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ITEM_SHOPKEEP,
        "Item Shopkeep",
        "{1}{R}",
        &["Human", "Citizen"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![TargetSpec::object(
                ObjectFilter::creature().attacking().equipped(true),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::Menace),
        )
        .with_text("Whenever you attack, target attacking equipped creature gains menace until end of turn."),
    )
}
