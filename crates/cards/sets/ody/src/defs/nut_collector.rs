use crate::helpers::*;
use crate::ids::NUT_COLLECTOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Nut Collector: At the beginning of your upkeep, you may create a 1/1 green Squirrel creature token.
// Threshold — All Squirrels get +2/+2 as long as there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NUT_COLLECTOR,
        "Nut Collector",
        "{5}{G}",
        &["Human", "Druid"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            may(Effect::create_tokens(token("pcy", token_ids::SQUIRREL), 1)),
        )
        .with_text(
            "At the beginning of your upkeep, you may create a 1/1 green Squirrel creature token.",
        ),
    )
    .with_ability(Ability::as_long_as(
        threshold(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::permanent().subtype("Squirrel"),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
}
