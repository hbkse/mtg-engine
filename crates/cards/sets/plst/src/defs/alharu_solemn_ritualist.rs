use crate::helpers::*;
use crate::ids::ALHARU_SOLEMN_RITUALIST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Alharu, Solemn Ritualist: When Alharu enters, put a +1/+1 counter on each of up to two other target creatures.
// Whenever a nontoken creature you control with a +1/+1 counter on it dies, create a 1/1 white Spirit creature token with flying.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALHARU_SOLEMN_RITUALIST,
        "Alharu, Solemn Ritualist",
        "{4}{W}",
        &["Human", "Monk"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[mtg_engine_core::ability::Keyword::Partner])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().other()).up_to(Amount::Fixed(2))],
            plus_one_counter(Objects::EachTarget),
        )
        .with_text("When Alharu enters, put a +1/+1 counter on each of up to two other target creatures."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(
                creatures_you_control()
                    .token(false)
                    .with_counter(CounterKind::PlusOnePlusOne),
            ),
            vec![],
            Effect::create_tokens(token("cmr", token_ids::SPIRIT_1_1_WHITE_FLYING), 1),
        )
        .with_text("Whenever a nontoken creature you control with a +1/+1 counter on it dies, create a 1/1 white Spirit creature token with flying."),
    )
}
