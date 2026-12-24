use crate::ids::LAST_NIGHT_TOGETHER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Last Night Together: Choose two target creatures. Untap them. Put two +1/+1 counters on each of them. They gain vigilance, indestructible, and haste until end of turn. After this main phase, there is an additional combat phase. Only the chosen creatures can attack during that combat phase.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LAST_NIGHT_TOGETHER, "Last Night Together", "{3}{R}{G}").spell(
        vec![TargetSpec::creature().exactly(Amount::Fixed(2))],
        Effect::seq(vec![
            Effect::call("chosen", Objects::EachTarget),
            Effect::Untap(Objects::EachTarget),
            Effect::PutCounters {
                on: Objects::EachTarget,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(2),
            },
            Effect::gain_keyword(Objects::EachTarget, Keyword::Vigilance),
            Effect::gain_keyword(Objects::EachTarget, Keyword::Indestructible),
            Effect::gain_keyword(Objects::EachTarget, Keyword::Haste),
            // Rules 500.8 / 508.1c. "This main phase": nothing if it
            // resolves outside one.
            Effect::when(
                Condition::Any(vec![
                    Condition::DuringStep(Step::PrecombatMain),
                    Condition::DuringStep(Step::PostcombatMain),
                ]),
                Effect::AdditionalCombatPhase {
                    only: Some(ObjectFilter::creature().among(Objects::named("chosen"))),
                },
            ),
        ]),
    )
}
