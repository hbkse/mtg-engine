use crate::helpers::*;
use crate::ids::INSPIRIT_FLAGSHIP_VESSEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Inspirit, Flagship Vessel: Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 8+.)
// 1+ | At the beginning of combat on your turn, put your choice of a +1/+1 counter or two charge counters on up to one other target artifact.
// 8+ | Flying
// Other artifacts you control have hexproof and indestructible.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(INSPIRIT_FLAGSHIP_VESSEL, "Inspirit, Flagship Vessel", "{U}{R}{W}")
        .legendary()
        .with_subtypes(&["Spacecraft"])
        .with_pt(5, 5)
        .with_ability(Ability::station())
        .station_symbol(
            1,
            vec![Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .other(),
                )
                .optional()],
                // Nothing to choose without a target.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::TargetsChosen,
                        n: 1,
                    },
                    Effect::ChoiceOf(vec![
                        plus_one(Objects::Target(0), 1),
                        put_counters(Objects::Target(0), named("charge"), 2),
                    ]),
                ),
            )
            .with_text("At the beginning of combat on your turn, put your choice of a +1/+1 counter or two charge counters on up to one other target artifact.")],
            false,
        )
        .station_symbol(
            8,
            [Keyword::Hexproof, Keyword::Indestructible]
                .into_iter()
                .map(|keyword| {
                    Ability::grant(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .you_control()
                            .other(),
                        keyword,
                    )
                })
                .fold(vec![Ability::Keyword(Keyword::Flying)], |mut all, a| {
                    all.push(a);
                    all
                }),
            true,
        )
}
