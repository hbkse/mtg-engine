use crate::helpers::*;
use crate::ids::SPIRIT_MIRROR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spirit Mirror: At the beginning of your upkeep, if there are no Reflection tokens on the battlefield, create a 2/2 white Reflection creature token.
// {0}: Destroy target Reflection.
pub fn card() -> CardDefinition {
    let reflection = || ObjectFilter::permanent().subtype("Reflection");
    CardDefinition::enchantment(SPIRIT_MIRROR, "Spirit Mirror", "{2}{W}{W}")
        .with_ability(
            Ability::triggered_if(
                Trigger::your_upkeep(),
                Condition::Not(Box::new(one_exists(reflection().token(true)))),
                vec![],
                Effect::create_tokens(
                    CardDefinition::creature_token(
                        "Reflection",
                        &[Color::White],
                        &["Reflection"],
                        2,
                        2,
                    ),
                    1,
                ),
            )
            .with_text("At the beginning of your upkeep, if there are no Reflection tokens on the battlefield, create a 2/2 white Reflection creature token."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{0}")],
                vec![TargetSpec::object(reflection())],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{0}: Destroy target Reflection."),
        )
}
