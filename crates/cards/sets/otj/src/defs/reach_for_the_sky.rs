use crate::ids::REACH_FOR_THE_SKY;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Reach for the Sky: Flash
// Enchant creature
// Enchanted creature gets +3/+2 and has reach.
// When this Aura is put into a graveyard from the battlefield, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        REACH_FOR_THE_SKY,
        "Reach for the Sky",
        "{3}{G}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Flash])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Reach))
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::attached_self(),
                FilterZone::Battlefield,
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("When this Aura is put into a graveyard from the battlefield, draw a card."),
    )
}
