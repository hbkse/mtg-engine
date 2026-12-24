use crate::helpers::*;
use crate::ids::VICIOUS_BATTLERAGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Vicious Battlerager: When this creature enters, you take the initiative.
// Spiked Retribution — Whenever this creature becomes blocked by a creature, that creature's controller loses 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
    VICIOUS_BATTLERAGER,
    "Vicious Battlerager",
    "{3}{B}",
    &["Dwarf", "Barbarian"],
    1,
    5,
)
.with_ability(
    Ability::when_enters(Effect::take_the_initiative())
        .with_text("When this creature enters, you take the initiative."),
)
.with_ability(
    Ability::triggered(
        // Rule 509.3d: once for each creature that blocks it.
        Trigger::BecomesBlocked {
            what: ObjectFilter::attached_self(),
            each_creature: true,
            by: None,
        },
        vec![],
        lose(5, PlayerRef::ControllerOf(That::Triggering)),
    )
    .with_text("Spiked Retribution — Whenever this creature becomes blocked by a creature, that creature's controller loses 5 life."),
)
}
