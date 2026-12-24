use crate::helpers::*;
use crate::ids::PAH_WRAITH;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::target::ObjectFilter;

// Pah-Wraith: First strike, haste
// Strange new worlds — Whenever this creature attacks, creatures you control get +X/+0 until end of turn, where X is the number of differently named lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PAH_WRAITH, "Pah-Wraith", "{5}{R}{R}", &["Wraith"], 4, 4)
        .with_keywords(&[FirstStrike, Haste])
        .with_ability(
            Ability::when_attacks(pump_all(
                creatures_you_control(),
                Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                    ),
                    what: Aggregate::DistinctNames,
                },
            ))
            .with_text("Strange new worlds — Whenever this creature attacks, creatures you control get +X/+0 until end of turn, where X is the number of differently named lands you control."),
        )
}
