use crate::ids::UNDYING_RAGE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Undying Rage: Enchant creature
// Enchanted creature gets +2/+2 and can't block.
// When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(UNDYING_RAGE, "Undying Rage", "{2}{R}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantBlock,
        }))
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
