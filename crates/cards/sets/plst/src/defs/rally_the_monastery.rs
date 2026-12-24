use crate::helpers::*;
use crate::ids::RALLY_THE_MONASTERY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rally the Monastery: This spell costs {2} less to cast if you've cast another spell this turn.
// Choose one —
// • Create two 1/1 white Monk creature tokens with prowess.
// • Up to two target creatures you control each get +2/+2 until end of turn.
// • Destroy target creature with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RALLY_THE_MONASTERY, "Rally the Monastery", "{3}{W}")
        // The spell being cast hasn't been cast yet when costs are
        // determined (601.2f comes before 601.2i), so this is "another".
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::happened_this_turn(EventFilter::cast(
                Who::You,
                ObjectFilter::spell(),
            ))),
        })
        .modal(vec![
            (
                vec![],
                Effect::create_tokens(token("tdm", token_ids::MONK_1_1_WHITE), 2),
            ),
            (
                vec![TargetSpec::object(creatures_you_control()).up_to(Amount::Fixed(2))],
                Effect::Pump {
                    what: Objects::EachTarget,
                    power: Amount::Fixed(2),
                    toughness: Amount::Fixed(2),
                },
            ),
            (
                vec![TargetSpec::object(ObjectFilter::creature().min_power(4))],
                Effect::Destroy(Objects::Target(0)),
            ),
        ])
}
