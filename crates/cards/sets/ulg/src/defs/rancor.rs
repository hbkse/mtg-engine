use crate::ids::RANCOR;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Rancor: Enchant creature
// Enchanted creature gets +2/+0 and has trample.
// When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(RANCOR, "Rancor", "{G}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Trample))
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::attached_self(),
                    FilterZone::Battlefield,
                ),
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text("When this Aura is put into a graveyard from the battlefield, return it to its owner's hand."),
        )
}
