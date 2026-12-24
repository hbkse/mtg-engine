use crate::helpers::*;
use crate::ids::BONE_DEVOURER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Bone Devourer: Flash
// Flying
// This creature enters with a number of +1/+1 counters on it equal to the number of creatures that died this turn.
// When this creature dies, you draw X cards and you lose X life, where X is the number of +1/+1 counters on it.
pub fn card() -> CardDefinition {
    // Rule 608.2h: the counters on it as it last existed on the battlefield.
    let x = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
    };
    CardDefinition::creature(BONE_DEVOURER, "Bone Devourer", "{3}{B}", &["Dragon"], 2, 2)
        .with_keywords(&[Keyword::Flash, Keyword::Flying])
        // Rule 614.1c: a replacement effect on how it enters.
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::creatures_died_this_turn(),
            condition: None,
        }))
        .with_ability(
            Ability::when_dies(Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: x(),
                },
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: x(),
                },
            ]))
            .with_text("When this creature dies, you draw X cards and you lose X life, where X is the number of +1/+1 counters on it."),
        )
}
