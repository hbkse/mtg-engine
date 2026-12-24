use crate::ids::FALKENRATH_TORTURER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Falkenrath Torturer: Sacrifice a creature: This creature gains flying until end of turn. If the sacrificed creature was a Human, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FALKENRATH_TORTURER, "Falkenrath Torturer", "{2}{B}", &["Vampire"], 2, 1)
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(ObjectFilter::creature())],
                vec![],
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::This, Keyword::Flying),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::PaidForCost,
                            filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Human"),
                        },
                        Effect::plus_one_counters_on_self(1),
                    ),
                ]),
            )
            .with_text("Sacrifice a creature: This creature gains flying until end of turn. If the sacrificed creature was a Human, put a +1/+1 counter on this creature."),
        )
}
