use crate::helpers::*;
use crate::ids::REVERED_ELDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo};
use mtg_engine_core::target::ObjectFilter;

// Revered Elder: {1}: Prevent the next 1 damage that would be dealt to this creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REVERED_ELDER,
        "Revered Elder",
        "{2}{W}",
        &["Human", "Cleric"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![],
            DamageShield::to(DamageTo::Each(ObjectFilter::attached_self()))
                .next(Amount::Fixed(1))
                .effect(),
        )
        .with_text(
            "{1}: Prevent the next 1 damage that would be dealt to this creature this turn.",
        ),
    )
}
