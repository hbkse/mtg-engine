use crate::helpers::*;
use crate::ids::EXCISE_THE_IMPERFECT;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Excise the Imperfect: Exile target nonland permanent. Its controller incubates X, where X is its mana value. (They create an Incubator token with X +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(EXCISE_THE_IMPERFECT, "Excise the Imperfect", "{1}{W}{W}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            // Rule 701.53a: the permanent's controller incubates.
            Effect::create_tokens_for(
                PlayerRef::ControllerOfTarget(0),
                token("mom", token_ids::INCUBATOR_PHYREXIAN),
                Amount::Fixed(1),
            )
            .entering_with_counters(
                CounterKind::PlusOnePlusOne,
                Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::ManaValue,
                },
            ),
        ]),
    )
}
