use crate::helpers::*;
use crate::ids::FOOD_COMA;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Food Coma: When this enchantment enters, exile target creature an opponent controls until this enchantment leaves the battlefield. Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FOOD_COMA, "Food Coma", "{3}{W}").with_ability(
        // Rule 610.3.
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().opponent_controls())],
            Effect::seq(vec![
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                },
                Effect::create_tokens(token("woe", token_ids::FOOD), 1),
            ]),
        )
        .with_text("When this enchantment enters, exile target creature an opponent controls until this enchantment leaves the battlefield. Create a Food token."),
    )
}
