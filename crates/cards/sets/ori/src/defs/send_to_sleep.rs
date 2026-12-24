use crate::helpers::*;
use crate::ids::SEND_TO_SLEEP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Send to Sleep: Tap up to two target creatures.
// Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, those creatures don't untap during their controllers' next untap steps.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SEND_TO_SLEEP, "Send to Sleep", "{1}{U}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
        Effect::seq(vec![
            Effect::Tap(Objects::EachTarget),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(instant_or_sorcery_in_graveyard()),
                        what: Aggregate::Count,
                    },
                    n: 2,
                },
                Effect::doesnt_untap_during_next_untap_step(Objects::EachTarget, None),
            ),
        ]),
    )
}
