use crate::ids::LINGERING_DEATH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::*;

// Lingering Death: Enchant creature
// At the beginning of the end step of enchanted creature's controller, that player sacrifices that creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        LINGERING_DEATH,
        "Lingering Death",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins_of(Step::End, PlayerRef::ControllerOfAttached),
            vec![],
            Effect::sacrifice_by(Objects::Attached, PlayerRef::Triggering),
        )
        .with_text("At the beginning of the end step of enchanted creature's controller, that player sacrifices that creature."),
    )
}
