use crate::helpers::*;
use crate::ids::KEMURI_ONNA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Kemuri-Onna: When this creature enters, target player discards a card.
// Whenever you cast a Spirit or Arcane spell, you may return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KEMURI_ONNA, "Kemuri-Onna", "{4}{B}", &["Spirit"], 3, 3)
.with_ability(Ability::triggered(Trigger::this_enters(), vec![TargetSpec::player()], discard_for(1, PlayerRef::Target(0))).with_text("When this creature enters, target player discards a card."))
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![], Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::This)),
            }).with_text("Whenever you cast a Spirit or Arcane spell, you may return this creature to its owner's hand."))
}
