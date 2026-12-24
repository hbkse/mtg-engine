use crate::ids::AUDACITY;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Audacity: Enchant creature
// Enchanted creature gets +2/+0 and has trample.
// When this Aura is put into a graveyard from the battlefield, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::aura(AUDACITY, "Audacity", "{G}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Trample))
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
