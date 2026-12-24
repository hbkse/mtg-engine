use crate::helpers::*;
use crate::ids::LANTERN_FLARE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Lantern Flare: Cleave {X}{R}{W} (You may cast this spell for its cleave cost. If you do, remove the words in square brackets.)
// Lantern Flare deals X damage to target creature or planeswalker and you gain X life. [X is the number of creatures you control.]
pub fn card() -> CardDefinition {
    let flare = |x: Amount| {
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: x.clone(),
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: x,
            },
        ])
    };
    CardDefinition::instant(LANTERN_FLARE, "Lantern Flare", "{1}{W}")
        // Rule 107.3c: X is defined by the text.
        .spell(
            vec![TargetSpec::object(creature_or_planeswalker())],
            flare(count(creatures_you_control())),
        )
        // Rule 702.148: without the bracketed words, X is the X announced
        // for the cleave cost (107.3a).
        .with_cleave(
            "{X}{R}{W}",
            vec![TargetSpec::object(creature_or_planeswalker())],
            flare(Amount::X),
        )
}
