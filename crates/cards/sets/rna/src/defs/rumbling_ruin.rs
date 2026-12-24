use crate::helpers::*;
use crate::ids::RUMBLING_RUIN;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Rumbling Ruin: When this creature enters, count the number of +1/+1 counters on creatures you control. Creatures your opponents control with power less than or equal to that number can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUMBLING_RUIN, "Rumbling Ruin", "{5}{R}", &["Elemental"], 6, 6)
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                // Rule 608.2h: the number is counted as this resolves and
                // kept (X), not re-counted as the restriction applies.
                Effect::SetX(Amount::Aggregate {
                    over: Objects::Matching(creatures_you_control()),
                    what: Aggregate::TotalCounters(CounterKind::PlusOnePlusOne),
                }),
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                    filter: opponents_creatures().max_power_amount(Amount::X),
                    restriction: Restriction::CantBlock,
                })]),
            ]))
            .with_text("When this creature enters, count the number of +1/+1 counters on creatures you control. Creatures your opponents control with power less than or equal to that number can't block this turn."),
        )
}
