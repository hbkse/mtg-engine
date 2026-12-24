use crate::ids::REJUVENATE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Rejuvenate: You gain 6 life.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REJUVENATE, "Rejuvenate", "{3}{G}")
        .with_ability(Ability::cycling("{2}"))
        .spell(vec![], Effect::gain_life(6))
}
