use crate::helpers::*;
use crate::ids::BOUNTEOUS_KIRIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;

// Bounteous Kirin: Flying
// Whenever you cast a Spirit or Arcane spell, you may gain life equal to that spell's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOUNTEOUS_KIRIN, "Bounteous Kirin", "{5}{G}{G}", &["Kirin", "Spirit"], 4, 4)
.legendary()
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![], Effect::Optional { effect: Box::new(Effect::GainLife { player: PlayerRef::Controller, amount: that_spells_mana_value() }) }).with_text("Whenever you cast a Spirit or Arcane spell, you may gain life equal to that spell's mana value."))
}
