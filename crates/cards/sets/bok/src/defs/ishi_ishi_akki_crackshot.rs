use crate::helpers::*;
use crate::ids::ISHI_ISHI_AKKI_CRACKSHOT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;

// Ishi-Ishi, Akki Crackshot: Whenever an opponent casts a Spirit or Arcane spell, Ishi-Ishi deals 2 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ISHI_ISHI_AKKI_CRACKSHOT, "Ishi-Ishi, Akki Crackshot", "{1}{R}", &["Goblin", "Warrior"], 1, 1)
.legendary()
.with_ability(Ability::triggered(Trigger::casts(Who::Opponent, spirit_or_arcane()), vec![], Effect::damage(2, DamageTo::Players(PlayerRef::Triggering))).with_text("Whenever an opponent casts a Spirit or Arcane spell, Ishi-Ishi deals 2 damage to that player."))
}
