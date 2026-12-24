use crate::helpers::*;
use crate::ids::MIND_RAKE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mind Rake: Target player discards two cards.
// Overload {1}{B} (You may cast this spell for its overload cost. If you do, change "target" in its text to "each.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MIND_RAKE, "Mind Rake", "{2}{B}")
        .spell(
            vec![TargetSpec::player()],
            discard_for(2, PlayerRef::Target(0)),
        )
        .with_overload("{1}{B}", discard_for(2, PlayerRef::EachPlayer))
}
