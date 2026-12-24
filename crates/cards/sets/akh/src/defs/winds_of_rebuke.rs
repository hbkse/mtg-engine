use crate::helpers::*;
use crate::ids::WINDS_OF_REBUKE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Winds of Rebuke: Return target nonland permanent to its owner's hand. Each player mills two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WINDS_OF_REBUKE, "Winds of Rebuke", "{1}{U}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::Mill {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(2),
            },
        ]),
    )
}
