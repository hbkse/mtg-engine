use crate::ids::OVERMASTER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Overmaster: The next instant or sorcery spell you cast this turn can't be countered. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(OVERMASTER, "Overmaster", "{R}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 611.2f.
            Effect::NextSpellThisTurn {
                spells: ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]),
                ability: Box::new(Ability::Static(StaticAbility::cant_be_countered(
                    ObjectFilter::spell().this(),
                ))),
            },
            Effect::draw(1),
        ]),
    )
}
