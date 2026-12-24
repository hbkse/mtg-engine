use crate::ids::CANNIBALIZE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Cannibalize: Choose two target creatures controlled by the same player. Exile one of those creatures and put two +1/+1 counters on the other.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CANNIBALIZE, "Cannibalize", "{1}{B}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::creature().same_controller_as(0),
        ],
        Effect::seq(vec![
            // Which is which is chosen now (rule 608.2d); a lone legal
            // target is the one exiled.
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::creature().among_targets(),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("chosen"),
            Effect::exile(Objects::named("chosen")),
            Effect::PutCounters {
                // It may be no creature without the one exiled (a God's
                // devotion).
                on: Objects::Matching(
                    ObjectFilter::permanent()
                        .among_targets()
                        .other_than(Objects::named("chosen")),
                ),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(2),
            },
        ]),
    )
}
