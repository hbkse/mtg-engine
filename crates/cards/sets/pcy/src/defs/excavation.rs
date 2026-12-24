use crate::helpers::*;
use crate::ids::EXCAVATION;
use mtg_engine_core::ability::{Ability, Activator, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Excavation: {1}, Sacrifice a land: Draw a card. Any player may activate this ability.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(EXCAVATION, "Excavation", "{1}{U}").with_ability(
        // Rule 602.1b: any player may activate it.
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            ],
            vec![],
            Effect::draw(1),
        )
        .activated_by(Activator::AnyPlayer)
        .with_text("{1}, Sacrifice a land: Draw a card. Any player may activate this ability."),
    )
}
