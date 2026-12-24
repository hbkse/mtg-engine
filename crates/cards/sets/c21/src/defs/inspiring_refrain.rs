use crate::helpers::*;
use crate::ids::INSPIRING_REFRAIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Inspiring Refrain: Draw two cards. Exile Inspiring Refrain with three time counters on it.
// Suspend 3—{2}{U} (Rather than cast this card from your hand, you may pay {2}{U} and exile it with three time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INSPIRING_REFRAIN, "Inspiring Refrain", "{4}{U}{U}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::draw(2),
                Effect::exile_with_time_counters(Objects::This, 3),
            ]),
        )
        .suspend(3, "{2}{U}")
}
