use crate::helpers::*;
use crate::ids::LONGSTALK_BRAWL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mechanics::gift::Gift;
use mtg_engine_core::target::TargetSpec;

// Longstalk Brawl: Gift a tapped Fish (You may promise an opponent a gift as you cast this spell. If you do, they create a tapped 1/1 blue Fish creature token before its other effects.)
// Choose target creature you control and target creature you don't control. Put a +1/+1 counter on the creature you control if the gift was promised. Then those creatures fight each other.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LONGSTALK_BRAWL, "Longstalk Brawl", "{G}")
        .gift(Gift::TappedFish)
        .spell(
            vec![
                TargetSpec::object(creatures_you_control()),
                TargetSpec::object(opponents_creature()),
            ],
            Effect::seq(vec![
                Effect::when(
                    Condition::GiftPromised,
                    plus_one_counter_on(Objects::Target(0)),
                ),
                Effect::Fight {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                },
            ]),
        )
}
