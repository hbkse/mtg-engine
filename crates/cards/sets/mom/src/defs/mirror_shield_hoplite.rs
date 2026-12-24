use crate::ids::MIRROR_SHIELD_HOPLITE;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Mirror-Shield Hoplite: Vigilance
// Whenever a creature you control becomes the target of a backup ability, copy that ability. You may choose new targets for the copy. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIRROR_SHIELD_HOPLITE,
        "Mirror-Shield Hoplite",
        "{R}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::On(
                EventFilter::new(EventKind::Targeted)
                    .object(ObjectFilter::creature().you_control())
                    .with(EventPredicate::BackupAbility),
            ),
            vec![],
            Effect::CopyAbility { target: Objects::Triggering },
        )
        .with_text("Whenever a creature you control becomes the target of a backup ability, copy that ability. You may choose new targets for the copy. This ability triggers only once each turn."),
    )
}
