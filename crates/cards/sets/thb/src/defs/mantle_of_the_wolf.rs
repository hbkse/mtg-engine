use crate::helpers::*;
use crate::ids::MANTLE_OF_THE_WOLF;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Mantle of the Wolf: Enchant creature
// Enchanted creature gets +4/+4.
// When this Aura is put into a graveyard from the battlefield, create two 2/2 green Wolf creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MANTLE_OF_THE_WOLF,
        "Mantle of the Wolf",
        "{3}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 4, 4))
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(ObjectFilter::attached_self(), FilterZone::Battlefield),
            vec![],
            Effect::create_tokens(token("thb", token_ids::WOLF_2_2_GREEN), 2),
        )
        .with_text("When this Aura is put into a graveyard from the battlefield, create two 2/2 green Wolf creature tokens."),
    )
}
