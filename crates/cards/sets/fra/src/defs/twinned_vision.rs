use crate::ids::TWINNED_VISION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Twinned Vision: Draw a card. If this spell wasn't cast from your hand, draw two cards instead. Flashback—{1}{U/R}{U/R}, Discard a card. (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(TWINNED_VISION, "Twinned Vision", "{1}{U/R}")
        .spell(
            vec![],
            // "... instead": a self-replacement (rule 614.15).
            Effect::if_else(
                Condition::Not(Box::new(Condition::CastFromHand)),
                Effect::draw(2),
                Effect::draw(1),
            ),
        )
        .with_ability(Ability::flashback("{1}{U/R}{U/R}"))
        .with_ability(Ability::FlashbackAdditionalCost(Cost::DiscardCard))
}
