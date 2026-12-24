use crate::ids::HEROES_REMEMBERED;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Heroes Remembered: You gain 20 life.
// Suspend 10—{W} (Rather than cast this card from your hand, you may pay {W} and exile it with ten time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HEROES_REMEMBERED, "Heroes Remembered", "{6}{W}{W}{W}")
        .spell(vec![], Effect::gain_life(20))
        .suspend(10, "{W}")
}
