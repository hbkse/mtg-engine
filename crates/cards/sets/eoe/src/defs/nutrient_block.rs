use crate::helpers::*;
use crate::ids::NUTRIENT_BLOCK;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Nutrient Block: Indestructible (Effects that say "destroy" don't destroy this artifact.)
// {2}, {T}, Sacrifice this artifact: You gain 3 life.
// When this artifact is put into a graveyard from the battlefield, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NUTRIENT_BLOCK, "Nutrient Block", "{1}")
        .with_subtypes(&["Food"])
        .with_keywords(&[Keyword::Indestructible])
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::gain_life(3),
            )
            .with_text("{2}, {T}, Sacrifice this artifact: You gain 3 life."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::attached_self(),
                    FilterZone::Battlefield,
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text(
                "When this artifact is put into a graveyard from the battlefield, draw a card.",
            ),
        )
}
