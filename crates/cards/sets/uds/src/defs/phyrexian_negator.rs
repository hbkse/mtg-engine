use crate::helpers::*;
use crate::ids::PHYREXIAN_NEGATOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Phyrexian Negator: Trample
// Whenever this creature is dealt damage, sacrifice that many permanents.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_NEGATOR,
        "Phyrexian Negator",
        "{2}{B}",
        &["Phyrexian", "Horror"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::permanent(),
                count: Amount::EventAmount,
            },
        )
        .with_text("Whenever this creature is dealt damage, sacrifice that many permanents."),
    )
}
