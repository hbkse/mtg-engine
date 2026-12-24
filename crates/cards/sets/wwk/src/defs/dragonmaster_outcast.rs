use crate::helpers::*;
use crate::ids::DRAGONMASTER_OUTCAST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Dragonmaster Outcast: At the beginning of your upkeep, if you control six or more lands, create a 5/5 red Dragon creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGONMASTER_OUTCAST,
        "Dragonmaster Outcast",
        "{R}",
        &["Human", "Shaman"],
        1,
        1,
    )
    .with_ability(Ability::triggered_if(
        Trigger::your_upkeep(),
        Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::permanent().with_type(Land).you_control(),
                ),
                what: Aggregate::Count,
            },
            n: 6,
        },
        vec![],
        Effect::create_tokens(token("fdn", token_ids::DRAGON_5_5_RED), 1),
    ).with_text("At the beginning of your upkeep, if you control six or more lands, create a 5/5 red Dragon creature token with flying."))
}
