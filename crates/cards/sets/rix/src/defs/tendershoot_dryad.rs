use crate::helpers::*;
use crate::ids::TENDERSHOOT_DRYAD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Tendershoot Dryad: Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)
// At the beginning of each upkeep, create a 1/1 green Saproling creature token.
// Saprolings you control get +2/+2 as long as you have the city's blessing.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TENDERSHOOT_DRYAD,
        "Tendershoot Dryad",
        "{4}{G}",
        &["Dryad"],
        2,
        2,
    )
    .with_ability(Ability::ascend())
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::create_tokens(token("rix", token_ids::SAPROLING), 1),
        )
        .with_text("At the beginning of each upkeep, create a 1/1 green Saproling creature token."),
    )
    .with_ability(Ability::as_long_as(
        Condition::citys_blessing(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::permanent().subtype("Saproling").you_control(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
}
