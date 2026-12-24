use crate::ids::FALKENRATH_ARISTOCRAT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Falkenrath Aristocrat: Flying, haste
// Sacrifice a creature: This creature gains indestructible until end of turn. If the sacrificed creature was a Human, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FALKENRATH_ARISTOCRAT, "Falkenrath Aristocrat", "{2}{B}{R}", &["Vampire", "Noble"], 4, 1)
        .with_keywords(&[Keyword::Flying, Keyword::Haste])
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(ObjectFilter::creature())],
                vec![],
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::This, Keyword::Indestructible),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::PaidForCost,
                            filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Human"),
                        },
                        Effect::plus_one_counters_on_self(1),
                    ),
                ]),
            )
            .with_text("Sacrifice a creature: This creature gains indestructible until end of turn. If the sacrificed creature was a Human, put a +1/+1 counter on this creature."),
        )
}
