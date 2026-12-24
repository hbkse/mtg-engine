use crate::helpers::*;
use crate::ids::IMPLEMENT_OF_EXAMINATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Implement of Examination: {U}, Sacrifice this artifact: Draw a card.
// When this artifact is put into a graveyard from the battlefield, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(IMPLEMENT_OF_EXAMINATION, "Implement of Examination", "{3}")
        .with_ability(
            Ability::activated(
                vec![mana("{U}"), Cost::SacrificeThis],
                vec![],
                Effect::draw(1),
            )
            .with_text("{U}, Sacrifice this artifact: Draw a card."),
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
