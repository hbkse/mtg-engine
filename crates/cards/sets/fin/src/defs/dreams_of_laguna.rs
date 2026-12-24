use crate::ids::DREAMS_OF_LAGUNA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Dreams of Laguna: Surveil 1, then draw a card.
// Flashback {3}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DREAMS_OF_LAGUNA, "Dreams of Laguna", "{1}{U}")
        .with_ability(Ability::flashback("{3}{U}"))
        .spell(
            vec![],
            Effect::seq(vec![Effect::surveil(1), Effect::draw(1)]),
        )
}
