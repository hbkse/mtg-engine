use crate::ids::ONDU_RISING;
use mtg_engine_core::ability::{Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Ondu Rising: Whenever a creature attacks this turn, it gains lifelink until end of turn.
// Awaken 4—{4}{W} (If you cast this spell for {4}{W}, also put four +1/+1 counters on target land you control and it becomes a 0/0 Elemental creature with haste. It's still a land.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ONDU_RISING, "Ondu Rising", "{1}{W}")
        .spell(
            vec![],
            // Rule 603.7b: a delayed triggered ability lasting this turn.
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::attacks(ObjectFilter::creature()))),
                Effect::gain_keyword(Objects::Triggering, Keyword::Lifelink),
            )
            .this_turn(),
        )
        .awaken(4, "{4}{W}")
}
