use crate::helpers::*;
use crate::ids::AKKI_BATTLE_SQUAD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};

// Akki Battle Squad: Whenever one or more modified creatures you control attack, untap all modified creatures you control. After this phase, there is an additional combat phase. This ability triggers only once each turn. (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(AKKI_BATTLE_SQUAD,
        "Akki Battle Squad", "{5}{R}", &["Goblin", "Samurai"], 6, 6)
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Attacked)
                    .object(creatures_you_control().modified(true)),
            ),
            vec![],
            Effect::seq(vec![
                Effect::Untap(Objects::Matching(creatures_you_control().modified(true))),
                Effect::additional_combat_phase(),
            ]),
        )
        .with_text("Whenever one or more modified creatures you control attack, untap all modified creatures you control. After this phase, there is an additional combat phase. This ability triggers only once each turn."),
    )
}
