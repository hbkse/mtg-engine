use crate::ids::STORYWEAVE;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Storyweave: Choose one —
// • Put two +1/+1 counters on target creature you control.
// • Put two lore counters on target Saga you control. The next time one or more enchantment creatures you control enter this turn, each enters with two additional +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STORYWEAVE, "Storyweave", "{2}{G}").modal(vec![
        (
            vec![TargetSpec::object(ObjectFilter::creature().you_control())],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(2),
            },
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Saga").you_control(),
            )],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::lore(),
                    count: Amount::Fixed(2),
                },
                // Rules 614.1c / 611.2a: used up by the next event in which
                // enchantment creatures you control enter, each of them
                // getting the counters.
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Replace {
                    event: ProposedEvent::Enters {
                        what: ObjectFilter::creature()
                            .with(Predicate::Type(vec![CardType::Enchantment]))
                            .you_control(),
                    },
                    instead: Instead::NextTimeOnly(Box::new(Instead::EntersWithCounters {
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(2),
                    })),
                })]),
            ]),
        ),
    ])
}
