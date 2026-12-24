use crate::helpers::*;
use crate::ids::SUSPENDED_SENTENCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Suspended Sentence: Destroy target creature an opponent controls. That player loses 3 life. Exile Suspended Sentence with three time counters on it.
// Suspend 3—{1}{B} (Rather than cast this card from your hand, you may pay {1}{B} and exile it with three time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUSPENDED_SENTENCE, "Suspended Sentence", "{3}{B}")
        .spell(
            vec![TargetSpec::creature().opponent_controls()],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                lose(3, PlayerRef::ControllerOfTarget(0)),
                Effect::exile_with_time_counters(Objects::This, 3),
            ]),
        )
        .suspend(3, "{1}{B}")
}
