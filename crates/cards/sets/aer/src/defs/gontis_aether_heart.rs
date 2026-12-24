use crate::ids::GONTIS_AETHER_HEART;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gonti's Aether Heart: Whenever Gonti's Aether Heart or another artifact you control enters, you get {E}{E} (two energy counters).
// Pay eight {E}, Exile Gonti's Aether Heart: Take an extra turn after this one.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GONTIS_AETHER_HEART, "Gonti's Aether Heart", "{6}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    ObjectFilter::permanent().with_type(CardType::Artifact).you_control(),
                ])),
                vec![],
                Effect::energy(PlayerRef::Controller, 2),
            )
            .with_text("Whenever Gonti's Aether Heart or another artifact you control enters, you get {E}{E} (two energy counters)."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::PayEnergy(8), Cost::ExileThis],
                vec![],
                Effect::ExtraTurn {
                    player: PlayerRef::Controller,
                    rules: vec![],
                },
            )
            .with_text("Pay eight {E}, Exile Gonti's Aether Heart: Take an extra turn after this one."),
        )
}
