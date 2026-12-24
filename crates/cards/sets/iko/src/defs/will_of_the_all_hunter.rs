use crate::ids::WILL_OF_THE_ALL_HUNTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Will of the All-Hunter: Target creature gets +2/+2 until end of turn. If it's blocking, instead put two +1/+1 counters on it.
// Cycling {2}
pub fn card() -> CardDefinition {
    CardDefinition::instant(WILL_OF_THE_ALL_HUNTER, "Will of the All-Hunter", "{1}{W}")
        .with_ability(Ability::cycling("{2}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::if_else(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature()
                        .in_combat()
                        .except(ObjectFilter::creature().attacking()),
                },
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(2),
                },
                Effect::pump(0, 2, 2),
            ),
        )
}
