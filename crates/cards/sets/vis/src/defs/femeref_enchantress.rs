use crate::ids::FEMEREF_ENCHANTRESS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Femeref Enchantress: Whenever an enchantment is put into a graveyard from the battlefield, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEMEREF_ENCHANTRESS,
        "Femeref Enchantress",
        "{G}{W}",
        &["Human", "Druid"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
                FilterZone::Battlefield,
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text(
            "Whenever an enchantment is put into a graveyard from the battlefield, draw a card.",
        ),
    )
}
