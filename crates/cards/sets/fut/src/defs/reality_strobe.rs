use crate::ids::REALITY_STROBE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Reality Strobe: Return target permanent to its owner's hand. Exile Reality Strobe with three time counters on it.
// Suspend 3—{2}{U} (Rather than cast this card from your hand, you may pay {2}{U} and exile it with three time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REALITY_STROBE, "Reality Strobe", "{4}{U}{U}")
        .spell(
            vec![TargetSpec::permanent()],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::exile_with_time_counters(Objects::This, 3),
            ]),
        )
        .suspend(3, "{2}{U}")
}
