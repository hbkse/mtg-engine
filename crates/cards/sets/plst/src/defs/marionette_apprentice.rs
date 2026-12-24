use crate::helpers::*;
use crate::ids::MARIONETTE_APPRENTICE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Marionette Apprentice: Fabricate 1 (When this creature enters, put a +1/+1 counter on it or create a 1/1 colorless Servo artifact creature token.)
// Whenever another creature or artifact you control is put into a graveyard from the battlefield, each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MARIONETTE_APPRENTICE, "Marionette Apprentice", "{1}{B}", &["Human", "Artificer"], 1, 2)
        .with_ability(Ability::fabricate(1))
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    artifact_or_creature().you_control().other(),
                    FilterZone::Battlefield,
                ),
                vec![],
                lose(1, PlayerRef::EachOpponent),
            )
            .with_text("Whenever another creature or artifact you control is put into a graveyard from the battlefield, each opponent loses 1 life."),
        )
}
