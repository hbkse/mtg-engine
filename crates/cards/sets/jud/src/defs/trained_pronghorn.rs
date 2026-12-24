use crate::ids::TRAINED_PRONGHORN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo};
use mtg_engine_core::target::ObjectFilter;

// Trained Pronghorn: Discard a card: Prevent all damage that would be dealt to this creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRAINED_PRONGHORN,
        "Trained Pronghorn",
        "{1}{W}",
        &["Antelope"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardCard],
            vec![],
            DamageShield::to(DamageTo::Each(ObjectFilter::attached_self())).effect(),
        )
        .with_text(
            "Discard a card: Prevent all damage that would be dealt to this creature this turn.",
        ),
    )
}
