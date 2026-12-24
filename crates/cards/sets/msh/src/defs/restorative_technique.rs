use crate::helpers::*;
use crate::ids::RESTORATIVE_TECHNIQUE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Restorative Technique: Target player gains 2 life, then searches their library for a basic land card, puts it onto the battlefield tapped, then shuffles. Put a +1/+1 counter on up to one target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RESTORATIVE_TECHNIQUE, "Restorative Technique", "{2}{G}").spell(
        vec![TargetSpec::player(), TargetSpec::creature().optional()],
        Effect::seq(vec![
            Effect::GainLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(2),
            },
            // Rule 701.23a: that player searches their own library.
            Effect::ForEachPlayer {
                players: PlayerRef::Target(0),
                effect: Box::new(Effect::search_library(
                    ObjectFilter::basic_land_card_in_library(),
                    1,
                    CardDestination::BattlefieldTapped,
                )),
            },
            plus_one_counter_on(Objects::Target(1)),
        ]),
    )
}
