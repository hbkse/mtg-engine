use crate::ids::SIDAR_JABARI;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Sidar Jabari: Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)
// Whenever Sidar Jabari attacks, tap target creature defending player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIDAR_JABARI,
        "Sidar Jabari",
        "{3}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::flanking())
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Whenever Sidar Jabari attacks, tap target creature defending player controls."),
    )
}
