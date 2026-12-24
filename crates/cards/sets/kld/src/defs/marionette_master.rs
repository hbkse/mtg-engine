use crate::ids::MARIONETTE_MASTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Marionette Master: Fabricate 3 (When this creature enters, put three +1/+1 counters on it or create three 1/1 colorless Servo artifact creature tokens.)
// Whenever an artifact you control is put into a graveyard from the battlefield, target opponent loses life equal to this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MARIONETTE_MASTER, "Marionette Master", "{4}{B}{B}", &["Human", "Artificer"], 1, 3)
        .with_ability(Ability::fabricate(3))
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::permanent()
                        .with_type(mtg_engine_core::card::CardType::Artifact)
                        .you_control(),
                    FilterZone::Battlefield,
                ),
                vec![TargetSpec::opponent()],
                // Rule 608.2h: its power as the ability resolves (as it
                // last existed if it has left).
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text("Whenever an artifact you control is put into a graveyard from the battlefield, target opponent loses life equal to this creature's power."),
        )
}
