use crate::helpers::*;
use crate::ids::BATTERSKULL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Batterskull: Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token, then attach this to it.)
// Equipped creature gets +4/+4 and has vigilance and lifelink.
// {3}: Return this Equipment to its owner's hand.
// Equip {5}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BATTERSKULL, "Batterskull", "{5}")
        .with_subtypes(&["Equipment"])
        .with_ability(living_weapon())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 4, 4))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Lifelink))
        .with_ability(
            Ability::activated(
                vec![mana("{3}")],
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text("{3}: Return this Equipment to its owner's hand."),
        )
        .with_ability(Ability::equip("{5}"))
}
