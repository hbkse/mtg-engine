use crate::helpers::*;
use crate::ids::CHROMATIC_STAR;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Chromatic Star: {1}, {T}, Sacrifice this artifact: Add one mana of any color.
// When this artifact is put into a graveyard from the battlefield, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CHROMATIC_STAR, "Chromatic Star", "{1}")
        .with_ability(mana_ability(
            vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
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
