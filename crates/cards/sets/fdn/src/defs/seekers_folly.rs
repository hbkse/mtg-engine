use crate::helpers::*;
use crate::ids::SEEKERS_FOLLY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Seeker's Folly: Choose one — Target opponent discards two cards; or creatures your opponents control get -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEEKERS_FOLLY, "Seeker's Folly", "{2}{B}").modal(vec![
        (
            vec![TargetSpec::opponent()],
            Effect::Discard {
                player: PlayerRef::Target(0),
                count: Some(mtg_engine_core::effect::Amount::Fixed(2)),
            },
        ),
        (
            vec![],
            Effect::Pump {
                what: Objects::Matching(opponents_creatures()),
                power: Amount::Fixed(-1),
                toughness: Amount::Fixed(-1),
            },
        ),
    ])
}
