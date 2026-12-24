use crate::helpers::*;
use crate::ids::STONE_HAVEN_OUTFITTER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// Stone Haven Outfitter: Equipped creatures you control get +1/+1.
// Whenever an equipped creature you control dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONE_HAVEN_OUTFITTER,
        "Stone Haven Outfitter",
        "{1}{W}",
        &["Kor", "Artificer", "Ally"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: creatures_you_control().equipped(true),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(1),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().equipped(true)),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever an equipped creature you control dies, draw a card."),
    )
}
