use crate::ids::CAPTAIN_AMERICAS_SHIELD;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Captain America's Shield: Indestructible
// Equipped creature gets +0/+8 and has vigilance.
// Whenever equipped creature attacks, tap target creature defending player controls.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(
        CAPTAIN_AMERICAS_SHIELD,
        "Captain America's Shield",
        "{2}",
        "{2}",
    )
    .legendary()
    .with_keywords(&[Indestructible])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 8))
    .with_ability(Ability::grant(ObjectFilter::attached(), Vigilance))
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached()),
            vec![TargetSpec::object(
                ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text(
            "Whenever equipped creature attacks, tap target creature defending player controls.",
        ),
    )
}
