use crate::ids::PLUNDER_THE_TROLLSHAWS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Plunder the Trollshaws: Draw a card. If this spell was cast from a graveyard, draw two cards instead.
// Flashback {3}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(PLUNDER_THE_TROLLSHAWS, "Plunder the Trollshaws", "{1}{U}")
        .spell(
            vec![],
            Effect::if_else(
                Condition::CastFromGraveyard,
                Effect::draw(2),
                Effect::draw(1),
            ),
        )
        .with_ability(Ability::flashback("{3}{U}"))
}
