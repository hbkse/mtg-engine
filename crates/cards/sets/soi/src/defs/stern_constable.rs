use crate::ids::STERN_CONSTABLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Stern Constable: {T}, Discard a card: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STERN_CONSTABLE,
        "Stern Constable",
        "{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{T}, Discard a card: Tap target creature."),
    )
}
