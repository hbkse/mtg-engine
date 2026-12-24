use crate::ids::BLOOD_HYPNOTIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{Restriction, StaticAbility};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Blood Hypnotist: This creature can't block.
// Whenever you sacrifice one or more Blood tokens, target creature can't block this turn. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOOD_HYPNOTIST,
        "Blood Hypnotist",
        "{2}{R}",
        &["Vampire"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Sacrificed)
                    .by(Who::You)
                    .object(ObjectFilter::permanent().token(true).subtype("Blood")),
            ),
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("Whenever you sacrifice one or more Blood tokens, target creature can't block this turn. This ability triggers only once each turn."),
    )
}
