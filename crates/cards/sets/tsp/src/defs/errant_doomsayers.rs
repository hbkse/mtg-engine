use crate::ids::ERRANT_DOOMSAYERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Errant Doomsayers: {T}: Tap target creature with toughness 2 or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ERRANT_DOOMSAYERS,
        "Errant Doomsayers",
        "{1}{W}",
        &["Human", "Rebel"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().max_toughness(2),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{T}: Tap target creature with toughness 2 or less."),
    )
}
