use crate::helpers::*;
use crate::ids::DEADLY_PLOT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Deadly Plot: Choose one — Destroy target creature or planeswalker; or return target Zombie creature card from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEADLY_PLOT, "Deadly Plot", "{3}{B}").modal(vec![
        (
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(
                creature_card_in_your_graveyard().subtype("Zombie"),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: true,
                counters: vec![],
            },
        ),
    ])
}
