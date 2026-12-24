use crate::helpers::*;
use crate::ids::GOBLIN_ASSAULT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Goblin Assault: At the beginning of your upkeep, create a 1/1 red Goblin creature token with haste.
// Goblin creatures attack each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GOBLIN_ASSAULT, "Goblin Assault", "{2}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::create_tokens(
                    token("ala", token_ids::GOBLIN_1_1_RED).with_keywords(&[Keyword::Haste]),
                    1,
                ),
            )
            .with_text("At the beginning of your upkeep, create a 1/1 red Goblin creature token with haste."),
        )
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature().subtype("Goblin"),
            restriction: Restriction::AttacksEachCombatIfAble,
        }))
}
