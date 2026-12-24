use crate::helpers::*;
use crate::ids::FERTILIDS_FAVOR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fertilid's Favor: Target player searches their library for a basic land card, puts it onto the battlefield tapped, then shuffles. Put two +1/+1 counters on up to one target artifact or creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FERTILIDS_FAVOR, "Fertilid's Favor", "{3}{G}").spell(
        vec![
            TargetSpec::player(),
            TargetSpec::object(artifact_or_creature()).optional(),
        ],
        Effect::seq(vec![
            // Rule 701.23a: that player searches their own library.
            Effect::ForEachPlayer {
                players: PlayerRef::Target(0),
                effect: Box::new(Effect::search_library(
                    ObjectFilter::basic_land_card_in_library(),
                    1,
                    CardDestination::BattlefieldTapped,
                )),
            },
            put_counters(
                Objects::Target(1),
                mtg_engine_core::object::CounterKind::PlusOnePlusOne,
                2,
            ),
        ]),
    )
}
