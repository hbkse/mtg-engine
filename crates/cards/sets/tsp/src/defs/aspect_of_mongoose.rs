use crate::ids::ASPECT_OF_MONGOOSE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Aspect of Mongoose: Enchant creature
// Enchanted creature has shroud. (It can't be the target of spells or abilities.)
// When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ASPECT_OF_MONGOOSE,
        "Aspect of Mongoose",
        "{1}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Shroud))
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
