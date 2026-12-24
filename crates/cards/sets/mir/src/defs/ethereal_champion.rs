use crate::ids::ETHEREAL_CHAMPION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo};
use mtg_engine_core::target::ObjectFilter;

// Ethereal Champion: Pay 1 life: Prevent the next 1 damage that would be dealt to this creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ETHEREAL_CHAMPION,
        "Ethereal Champion",
        "{2}{W}{W}{W}",
        &["Avatar"],
        3,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::PayLife(1)],
            vec![],
            DamageShield::to(DamageTo::Each(ObjectFilter::attached_self()))
                .next(Amount::Fixed(1))
                .effect(),
        )
        .with_text(
            "Pay 1 life: Prevent the next 1 damage that would be dealt to this creature this turn.",
        ),
    )
}
