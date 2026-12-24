use crate::helpers::*;
use crate::ids::BEACON_OF_TOMORROWS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Beacon of Tomorrows: Target player takes an extra turn after this one. Shuffle Beacon of Tomorrows into its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BEACON_OF_TOMORROWS, "Beacon of Tomorrows", "{6}{U}{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::ExtraTurn {
                player: PlayerRef::Target(0),
                rules: vec![],
            },
            shuffle_this_in(),
        ]),
    )
}
