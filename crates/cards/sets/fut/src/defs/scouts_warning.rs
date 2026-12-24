use crate::ids::SCOUTS_WARNING;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Scout's Warning: The next creature card you play this turn can be played as though it had flash.
// Draw a card.
pub fn card() -> CardDefinition {
    let creature = || ObjectFilter::spell().with_type(CardType::Creature);
    CardDefinition::instant(SCOUTS_WARNING, "Scout's Warning", "{W}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 611.2f: the next creature spell.
            Effect::NextSpellThisTurn {
                spells: creature(),
                ability: Box::new(Ability::Static(StaticAbility::CastAsThoughFlash {
                    spells: creature(),
                })),
            },
            Effect::draw(1),
        ]),
    )
}
