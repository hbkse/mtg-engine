use crate::ids::RITE_OF_HARMONY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Rite of Harmony: Whenever a creature or enchantment you control enters this turn, draw a card.
// Flashback {2}{G}{W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(RITE_OF_HARMONY, "Rite of Harmony", "{G}{W}")
        .with_ability(Ability::flashback("{2}{G}{W}"))
        .spell(
            vec![],
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::enters(
                    ObjectFilter::permanent()
                        .any_type(&[CardType::Creature, CardType::Enchantment])
                        .you_control(),
                ))),
                Effect::draw(1),
            )
            .this_turn(),
        )
}
