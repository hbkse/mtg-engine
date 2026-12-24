use crate::helpers::*;
use crate::ids::OMARTHIS_GHOSTFIRE_INITIATE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Omarthis, Ghostfire Initiate: Omarthis enters with X +1/+1 counters on it.
// Whenever you put one or more +1/+1 counters on another colorless creature, you may put a +1/+1 counter on Omarthis.
// When Omarthis dies, manifest a number of cards from the top of your library equal to the number of counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OMARTHIS_GHOSTFIRE_INITIATE, "Omarthis, Ghostfire Initiate", "{X}{X}", &["Spirit", "Snake"], 0, 0)
        .legendary()
        .with_ability(enters_with_plus_one_counters(Amount::X))
        .with_ability(
            Ability::triggered(
                Trigger::counters_put(
                    ObjectFilter::creature().colorless().other(),
                    CounterKind::PlusOnePlusOne,
                    Who::You,
                ),
                vec![],
                may(plus_one_counter(Objects::This)),
            )
            .with_text("Whenever you put one or more +1/+1 counters on another colorless creature, you may put a +1/+1 counter on Omarthis."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                // Rule 608.2h: every counter it had, as it last existed.
                Effect::manifest(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::TotalCounters,
                    }),
                }),
            )
            .with_text("When Omarthis dies, manifest a number of cards from the top of your library equal to the number of counters on it."),
        )
}
