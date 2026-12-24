use crate::ids::SHACKLEGEIST;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate, TargetSpec};

// Shacklegeist: Flying
// This creature can block only creatures with flying.
// Tap two untapped Spirits you control: Tap target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHACKLEGEIST, "Shacklegeist", "{1}{U}", &["Spirit"], 2, 2)
        .with_keywords(&[Flying])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::can_block_only(ObjectFilter::creature().with_keyword(Flying)),
        }))
        .with_ability(
            Ability::activated(
                vec![Cost::tap_matching(
                    ObjectFilter::permanent().subtype("Spirit").you_control(),
                    2,
                )],
                vec![TargetSpec::object(ObjectFilter::creature().with(
                    Predicate::Not(Box::new(Predicate::Controller(ControllerFilter::You))),
                ))],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text(
                "Tap two untapped Spirits you control: Tap target creature you don't control.",
            ),
        )
}
