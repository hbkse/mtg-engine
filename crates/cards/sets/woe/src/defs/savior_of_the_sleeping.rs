use crate::helpers::*;
use crate::ids::SAVIOR_OF_THE_SLEEPING;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Savior of the Sleeping: Vigilance
// Whenever an enchantment you control is put into a graveyard from the battlefield, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAVIOR_OF_THE_SLEEPING,
        "Savior of the Sleeping",
        "{2}{W}",
        &["Human", "Knight"],
        2,
        3,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::permanent()
                    .with_type(CardType::Enchantment)
                    .you_control(),
                FilterZone::Battlefield,
            ),
            vec![],
            plus_one(Objects::This, 1),
        )
        .with_text("Whenever an enchantment you control is put into a graveyard from the battlefield, put a +1/+1 counter on this creature."),
    )
}
