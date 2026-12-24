use crate::helpers::*;
use crate::ids::AFTERBURNER_EXPERT;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Afterburner Expert: Exhaust — {2}{G}{G}: Put two +1/+1 counters on this creature. (Activate each exhaust ability only once.)
// Whenever you activate an exhaust ability, return this card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AFTERBURNER_EXPERT,
        "Afterburner Expert",
        "{2}{G}",
        &["Goblin", "Artificer"],
        4,
        2,
    )
    .with_ability(
        Ability::exhaust(
            vec![Cost::Mana(cost("{2}{G}{G}"))],
            vec![],
            put_counters(Objects::This, CounterKind::PlusOnePlusOne, 2),
            false,
        )
        .with_text("Exhaust — {2}{G}{G}: Put two +1/+1 counters on this creature."),
    )
    .with_ability(
        // Rule 113.6k: it works from the graveyard.
        Ability::triggered_from_graveyard(
            Trigger::activates_exhaust(Who::You),
            None,
            vec![],
            Effect::PutOntoBattlefield {
                what: Objects::This,
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("Whenever you activate an exhaust ability, return this card from your graveyard to the battlefield."),
    )
}
