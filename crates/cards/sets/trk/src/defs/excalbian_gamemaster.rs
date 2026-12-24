use crate::helpers::*;
use crate::ids::EXCALBIAN_GAMEMASTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Excalbian Gamemaster: Strange new worlds — When this creature enters, create X 1/1 red Officer creature tokens, where X is the number of differently named lands you control.
// Whenever this creature or another creature you control dies, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXCALBIAN_GAMEMASTER,
        "Excalbian Gamemaster",
        "{5}{W}",
        &["Excalbian"],
        6,
        6,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens_for(
            PlayerRef::Controller,
            token("trk", token_ids::OFFICER),
            Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
                what: Aggregate::DistinctNames,
            },
        ))
        .with_text("Strange new worlds — When this creature enters, create X 1/1 red Officer creature tokens, where X is the number of differently named lands you control."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                creatures_you_control(),
            ])),
            vec![TargetSpec::creature().you_control()],
            plus_counter(0),
        )
        .with_text("Whenever this creature or another creature you control dies, put a +1/+1 counter on target creature you control."),
    )
}
