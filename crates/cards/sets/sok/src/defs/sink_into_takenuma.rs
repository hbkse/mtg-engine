use crate::helpers::*;
use crate::ids::SINK_INTO_TAKENUMA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Sink into Takenuma: Sweep — Return any number of Swamps you control to their owner's hand. Target player discards a card for each Swamp returned this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SINK_INTO_TAKENUMA, "Sink into Takenuma", "{3}{B}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                sweep("Swamp"),
                Effect::Discard {
                    player: PlayerRef::Target(0),
                    count: Some(Amount::named("swept")),
                },
            ]),
        )
}
