use crate::helpers::*;
use crate::ids::BURROG_BARRAGE;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::TargetSpec;

// Burrog Barrage: Target creature you control gets +1/+0 until end of turn if you've cast another instant or sorcery spell this turn. Then it deals damage equal to its power to up to one target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BURROG_BARRAGE, "Burrog Barrage", "{1}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(opponents_creature())
                .optional()
                .separate_word(),
        ],
        {
            let cast_this_turn = |n: i32| Condition::AmountAtLeast {
                amount: Amount::count_this_turn(EventFilter::cast(
                    Who::You,
                    instant_or_sorcery_spell(),
                )),
                n,
            };
            Effect::seq(vec![
                // "Another": this spell counts itself if you cast it
                // (rule 601.2a); you didn't cast a copy (707.10), so any cast
                // instant or sorcery is another one.
                Effect::when(
                    Condition::Any(vec![
                        Condition::All(vec![Condition::YouCastIt, cast_this_turn(2)]),
                        Condition::All(vec![
                            Condition::Not(Box::new(Condition::YouCastIt)),
                            cast_this_turn(1),
                        ]),
                    ]),
                    Effect::pump(0, 1, 0),
                ),
                Effect::DealDamage {
                    from: Objects::Target(0),
                    to: DamageTo::Target(1),
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Power,
                    },
                },
            ])
        },
    )
}
