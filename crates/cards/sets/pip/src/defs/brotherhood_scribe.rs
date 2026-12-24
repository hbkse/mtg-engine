use crate::helpers::ice_age;
use crate::helpers::*;
use crate::ids::BROTHERHOOD_SCRIBE;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;

// Brotherhood Scribe: Metalcraft — {T}: You get {E} (an energy counter). Activate only if you control three or more artifacts.
// Whenever you get one or more {E} during your turn, creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BROTHERHOOD_SCRIBE, "Brotherhood Scribe", "{1}{W}", &["Human", "Artificer"], 1, 3)
        .with_ability(ice_age::only_if(
            Ability::activated(vec![Cost::Tap], vec![], Effect::energy(PlayerRef::Controller, 1))
                .with_text("Metalcraft — {T}: You get {E} (an energy counter). Activate only if you control three or more artifacts."),
            metalcraft(),
        ))
        .with_ability(
            Ability::triggered(
                Trigger::While {
                    trigger: Box::new(Trigger::gets_counters(Who::You, CounterKind::energy())),
                    condition: Condition::YourTurn,
                },
                vec![],
                Effect::Pump {
                    what: Objects::Matching(creatures_you_control()),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                },
            )
            .with_text("Whenever you get one or more {E} during your turn, creatures you control get +1/+1 until end of turn."),
        )
}
