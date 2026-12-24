use crate::helpers::*;
use crate::ids::ORAN_RIEF_HYDRA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Oran-Rief Hydra: Trample
// Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature. If that land is a Forest, put two +1/+1 counters on this creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ORAN_RIEF_HYDRA, "Oran-Rief Hydra", "{4}{G}{G}", &["Hydra"], 5, 5)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![],
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::Triggering,
                        filter: ObjectFilter::permanent().subtype("Forest"),
                    },
                    put_counters(Objects::This, CounterKind::PlusOnePlusOne, 2),
                    put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
                ),
            )
            .with_text("Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature. If that land is a Forest, put two +1/+1 counters on this creature instead."),
        )
}
