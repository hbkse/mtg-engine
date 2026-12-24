use crate::ids::EMRAKULS_INFLUENCE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Emrakul's Influence: Whenever you cast an Eldrazi creature spell with mana value 7 or greater, draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(EMRAKULS_INFLUENCE, "Emrakul's Influence", "{2}{G}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::casts(
                    Who::You,
                    ObjectFilter::spell()
                        .with_type(CardType::Creature)
                        .subtype("Eldrazi")
                        .min_mana_value(7),
                ),
                vec![],
                Effect::draw(2),
            )
            .with_text("Whenever you cast an Eldrazi creature spell with mana value 7 or greater, draw two cards."),
        )
}
