use crate::ids::FEINT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Feint: Tap all creatures blocking target attacking creature. Prevent all combat damage that would be dealt this turn by that creature and each creature blocking it.
pub fn card() -> CardDefinition {
    let blockers = || {
        Objects::Matching(
            ObjectFilter::creature()
                .blocking(ObjectFilter::in_zone(FilterZone::Any).among(Objects::Target(0))),
        )
    };
    CardDefinition::instant(FEINT, "Feint", "{R}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().attacking())],
        Effect::seq(vec![
            Effect::Tap(blockers()),
            DamageShield::dealt_by(Objects::Target(0)).combat().effect(),
            Effect::ForEachObject {
                what: blockers(),
                effect: Box::new(DamageShield::dealt_by(Objects::Affected).combat().effect()),
            },
        ]),
    )
}
