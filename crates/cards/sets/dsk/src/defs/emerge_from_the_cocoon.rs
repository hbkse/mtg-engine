use crate::helpers::*;
use crate::ids::EMERGE_FROM_THE_COCOON;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Emerge from the Cocoon: Return target creature card from your graveyard to the battlefield. You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EMERGE_FROM_THE_COCOON, "Emerge from the Cocoon", "{4}{W}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard())],
        Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
            Effect::gain_life(3),
        ]),
    )
}
