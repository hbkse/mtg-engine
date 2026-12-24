use crate::ids::EXPOSE_EVIL;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Expose Evil: Tap up to two target creatures.
// Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(EXPOSE_EVIL, "Expose Evil", "{1}{W}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
        Effect::seq(vec![
            Effect::Tap(Objects::EachTarget),
            Effect::investigate(),
        ]),
    )
}
