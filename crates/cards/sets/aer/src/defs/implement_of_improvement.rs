use crate::helpers::*;
use crate::ids::IMPLEMENT_OF_IMPROVEMENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Implement of Improvement: {W}, Sacrifice this artifact: You gain 2 life.
// When this artifact is put into a graveyard from the battlefield, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(IMPLEMENT_OF_IMPROVEMENT, "Implement of Improvement", "{1}")
        .with_ability(
            Ability::activated(
                vec![mana("{W}"), Cost::SacrificeThis],
                vec![],
                Effect::gain_life(2),
            )
            .with_text("{W}, Sacrifice this artifact: You gain 2 life."),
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
