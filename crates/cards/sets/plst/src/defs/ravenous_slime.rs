use crate::helpers::*;
use crate::ids::RAVENOUS_SLIME;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::*;
use mtg_engine_core::target::*;

// Ravenous Slime: This creature can't be blocked by creatures with power 2 or less.
// If a creature an opponent controls would die, instead exile it and put a number of +1/+1 counters equal to that creature's power on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAVENOUS_SLIME, "Ravenous Slime", "{2}{G}", &["Ooze"], 1, 1)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
        }))
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::creature().opponent_controls(),
            },
            instead: Instead::Then(
                Box::new(Instead::Exile),
                Box::new(Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    // Rule 608.2h: its power as it last existed on the
                    // battlefield.
                    count: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::Power,
                    },
                }),
            ),
        }))
}
