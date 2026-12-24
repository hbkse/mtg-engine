use crate::ids::LITHOMANCERS_FOCUS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, Effect};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Lithomancer's Focus: Target creature gets +2/+2 until end of turn. Prevent all damage that would be dealt to that creature this turn by colorless sources.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LITHOMANCERS_FOCUS, "Lithomancer's Focus", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            // Rule 615.9: the source's colour is judged as it would deal the damage.
            DamageShield::to(DamageTo::Target(0))
                .from_sources(
                    ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any).with(
                        Predicate::ColorCount {
                            min: None,
                            max: Some(0),
                        },
                    ),
                )
                .effect(),
        ]),
    )
}
