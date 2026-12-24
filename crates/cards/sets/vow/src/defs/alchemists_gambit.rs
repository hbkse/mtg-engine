use crate::helpers::*;
use crate::ids::ALCHEMISTS_GAMBIT;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;

// Alchemist's Gambit: Cleave {4}{U}{U}{R} (You may cast this spell for its cleave cost. If you do, remove the words in square brackets.)
// Take an extra turn after this one. During that turn, damage can't be prevented. [At the beginning of that turn's end step, you lose the game.]
// Exile Alchemist's Gambit.
pub fn card() -> CardDefinition {
    // Rules 500.7 / 615.12.
    let extra_turn = || Effect::ExtraTurn {
        player: PlayerRef::Controller,
        rules: vec![StaticAbility::damage_cant_be_prevented()],
    };
    CardDefinition::sorcery(ALCHEMISTS_GAMBIT, "Alchemist's Gambit", "{1}{R}{R}")
        .spell(
            vec![],
            Effect::seq(vec![
                extra_turn(),
                // Rule 603.7a: tied to that extra turn, whatever other
                // turns come first.
                Effect::Delayed {
                    at: DelayedAt::EndStepOfExtraTurn(None),
                    effect: Box::new(Effect::LoseGame {
                        player: PlayerRef::Controller,
                    }),
                    targets: vec![],
                    this_turn: false,
                },
                Effect::exile(Objects::This),
            ]),
        )
        // Rule 702.148a: without the bracketed words.
        .with_cleave(
            "{4}{U}{U}{R}",
            vec![],
            Effect::seq(vec![extra_turn(), Effect::exile(Objects::This)]),
        )
}
