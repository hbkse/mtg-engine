use crate::helpers::*;
use crate::ids::ESSENCE_FLUX;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Essence Flux: Exile target creature you control, then return that card to the battlefield under its owner's control. If it's a Spirit, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ESSENCE_FLUX, "Essence Flux", "{U}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            // 400.7j: "that card" is the object it became in exile; a token
            // stays in exile (111.8).
            Effect::PutOntoBattlefield {
                what: Objects::named("exiled"),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            }
            .named("entered"),
            // Checked on the battlefield, after it has returned.
            Effect::when(
                Condition::AmountAtLeast {
                    amount: count(
                        ObjectFilter::in_zone(FilterZone::Battlefield)
                            .among(Objects::named("entered"))
                            .subtype("Spirit"),
                    ),
                    n: 1,
                },
                plus_one_counter_on(Objects::named("entered")),
            ),
        ]),
    )
}
