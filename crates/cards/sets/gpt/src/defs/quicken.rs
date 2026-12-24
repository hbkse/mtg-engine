use crate::ids::QUICKEN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Quicken: The next sorcery spell you cast this turn can be cast as though it
// had flash. Draw a card.
pub fn card() -> CardDefinition {
    let sorcery = || ObjectFilter::spell().with_type(CardType::Sorcery);
    CardDefinition::instant(QUICKEN, "Quicken", "{U}").spell(
        vec![],
        Effect::seq(vec![
            // Rules 611.2f / 601.3: a one-use casting permission.
            Effect::NextSpellThisTurn {
                spells: sorcery(),
                ability: Box::new(Ability::Static(StaticAbility::CastAsThoughFlash {
                    spells: sorcery(),
                })),
            },
            Effect::draw(1),
        ]),
    )
}
