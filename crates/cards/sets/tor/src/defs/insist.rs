use crate::ids::INSIST;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Insist: The next creature spell you cast this turn can't be countered.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INSIST, "Insist", "{G}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 611.2f.
            Effect::NextSpellThisTurn {
                spells: ObjectFilter::spell().with_type(CardType::Creature),
                ability: Box::new(Ability::Static(StaticAbility::cant_be_countered(
                    ObjectFilter::spell().this(),
                ))),
            },
            Effect::draw(1),
        ]),
    )
}
