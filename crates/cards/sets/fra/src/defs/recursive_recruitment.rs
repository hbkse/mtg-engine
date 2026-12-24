use crate::helpers::*;
use crate::ids::RECURSIVE_RECRUITMENT;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Recursive Recruitment: Create two 2/2 colorless Wizard Soldier creature tokens named Cadet. If this spell was cast from a graveyard, put a +1/+1 counter on each of them for every three cards in your graveyard. Flashback {6}{U}{B} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RECURSIVE_RECRUITMENT, "Recursive Recruitment", "{2}{U}{B}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("fra", token_ids::CADET), 2).named("created"),
                Effect::when(
                    Condition::CastFromGraveyard,
                    Effect::PutCounters {
                        on: Objects::named("created"),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::DividedBy {
                            of: Box::new(count(ObjectFilter::card_in_graveyard().you_control())),
                            divisor: 3,
                            round_up: false,
                        },
                    },
                ),
            ]),
        )
        .with_ability(Ability::flashback("{6}{U}{B}"))
}
