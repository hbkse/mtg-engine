use crate::ids::OPEN_COMMUNICATIONS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Open Communications: Draw a card.
// Beam me up {2}{U} (You may cast this card from your graveyard for {2}{U} if you also return a creature you control to its owner's hand. Then exile this spell.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(OPEN_COMMUNICATIONS, "Open Communications", "{U}")
        .spell(vec![], Effect::draw(1))
        .with_ability(Ability::beam_me_up("{2}{U}"))
}
