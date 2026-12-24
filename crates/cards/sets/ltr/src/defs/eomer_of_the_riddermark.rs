use crate::helpers::*;
use crate::ids::EOMER_OF_THE_RIDDERMARK;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Éomer of the Riddermark: Haste
// Whenever Éomer attacks, if you control a creature with the greatest power among creatures on the battlefield, create a 1/1 white Human Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EOMER_OF_THE_RIDDERMARK, "Éomer of the Riddermark", "{4}{R}", &["Human", "Knight"], 5, 4)
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            // No creature has greater power; ties count.
            you_control_one(ObjectFilter::creature().min_power_amount(Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::creature()),
                what: Aggregate::GreatestPower,
            })),
            vec![],
            Effect::create_tokens(token("ltr", token_ids::HUMAN_SOLDIER_1_1_WHITE), 1),
        )
        .with_text("Whenever Éomer attacks, if you control a creature with the greatest power among creatures on the battlefield, create a 1/1 white Human Soldier creature token."),
    )
}
