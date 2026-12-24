use crate::helpers::*;
use crate::ids::NINJA_PIZZA;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Ninja Pizza: Foods you control have "{T}, Sacrifice this artifact: Add one mana of any color."
// At the beginning of your second main phase, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NINJA_PIZZA, "Ninja Pizza", "{2}{G}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::permanent().subtype("Food").you_control(),
            ability: Box::new(crate::tokens::sacrifice_for_mana(1)),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::StepBegan)
                        .with(EventPredicate::Step(Step::PostcombatMain))
                        .by(Who::You)
                        .nth(1),
                ),
                vec![],
                Effect::create_tokens(token("tmc", token_ids::FOOD), 1),
            )
            .with_text("At the beginning of your second main phase, create a Food token."),
        )
}
