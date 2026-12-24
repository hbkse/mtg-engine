use crate::ids::KEI_TAKAHASHI;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::TargetSpec;

// Kei Takahashi: {T}: Prevent the next 2 damage that would be dealt to target creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEI_TAKAHASHI,
        "Kei Takahashi",
        "{2}{G}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(2)),
        )
        .with_text(
            "{T}: Prevent the next 2 damage that would be dealt to target creature this turn.",
        ),
    )
}
