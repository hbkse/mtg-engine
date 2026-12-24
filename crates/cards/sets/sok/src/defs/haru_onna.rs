use crate::helpers::*;
use crate::ids::HARU_ONNA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Haru-Onna: When this creature enters, draw a card.
// Whenever you cast a Spirit or Arcane spell, you may return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HARU_ONNA, "Haru-Onna", "{3}{G}", &["Spirit"], 2, 1)
.with_ability(Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."))
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![], Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::This)),
            }).with_text("Whenever you cast a Spirit or Arcane spell, you may return this creature to its owner's hand."))
}
