use crate::helpers::*;
use crate::ids::BUDOKA_PUPIL_ICHIGA_WHO_TOPPLES_OAKS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Budoka Pupil: Whenever you cast a Spirit or Arcane spell, you may put a ki counter on this creature.
// At the beginning of the end step, if there are two or more ki counters on this creature, you may flip it.
// // Ichiga, Who Topples Oaks: Trample
// Remove a ki counter from Ichiga: Target creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BUDOKA_PUPIL_ICHIGA_WHO_TOPPLES_OAKS, "Budoka Pupil", "{1}{G}{G}", &["Human", "Monk"], 2, 2)
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().any_of(vec![
                    ObjectFilter::spell().subtype("Spirit"),
                    ObjectFilter::spell().subtype("Arcane"),
                ]),
            ),
            vec![],
            Effect::Optional { effect: Box::new(put_counters(Objects::This, named("ki"), 1)) },
        )
        .with_text("Whenever you cast a Spirit or Arcane spell, you may put a ki counter on this creature."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::AmountAtLeast {
                amount: Amount::Quantity { of: Objects::This, what: Quantity::Counters(named("ki")) },
                n: 2,
            },
            vec![],
            Effect::Optional { effect: Box::new(Effect::Flip(Objects::This)) },
        )
        .with_text("At the beginning of the end step, if there are two or more ki counters on this creature, you may flip it."),
    )
    .flips_into(
        CardDefinition::creature(BUDOKA_PUPIL_ICHIGA_WHO_TOPPLES_OAKS, "Ichiga, Who Topples Oaks", "", &["Spirit"], 4, 3)
            .legendary()
            .with_keywords(&[Keyword::Trample])
            .with_ability(
                Ability::activated(
                    vec![Cost::RemoveCounters { counter: named("ki"), count: 1 }],
                    vec![TargetSpec::creature()],
                    Effect::pump(0, 2, 2),
                )
                .with_text("Remove a ki counter from Ichiga: Target creature gets +2/+2 until end of turn."),
            ),
    )
}
