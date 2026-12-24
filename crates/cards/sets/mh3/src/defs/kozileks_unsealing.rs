use crate::helpers::*;
use crate::ids::KOZILEKS_UNSEALING;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Kozilek's Unsealing: Devoid (This card has no color.)
// Whenever you cast a creature spell with mana value 4, 5, or 6, create two 0/1 colorless Eldrazi Spawn creature tokens with "Sacrifice this token: Add {C}."
// Whenever you cast a creature spell with mana value 7 or greater, draw three cards.
pub fn card() -> CardDefinition {
    let creature_spell = || ObjectFilter::spell().with_type(CardType::Creature);
    CardDefinition::enchantment(KOZILEKS_UNSEALING, "Kozilek's Unsealing", "{2}{U}")
        .devoid()
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(creature_spell().with(Predicate::ManaValue {
                    min: Some(4),
                    max: Some(6),
                })),
                vec![],
                Effect::create_tokens(token("mh3", token_ids::ELDRAZI_SPAWN), 2),
            )
            .with_text("Whenever you cast a creature spell with mana value 4, 5, or 6, create two 0/1 colorless Eldrazi Spawn creature tokens with \"Sacrifice this token: Add {C}.\""),
        )
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(creature_spell().min_mana_value(7)),
                vec![],
                Effect::draw(3),
            )
            .with_text("Whenever you cast a creature spell with mana value 7 or greater, draw three cards."),
        )
}
