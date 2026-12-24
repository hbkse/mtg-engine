use crate::ids::FORSAKEN_DRIFTERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Forsaken Drifters: When this creature dies, mill four cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORSAKEN_DRIFTERS,
        "Forsaken Drifters",
        "{3}{B}",
        &["Zombie"],
        4,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached_self()),
            vec![],
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(4),
            },
        )
        .with_text("When this creature dies, mill four cards."),
    )
}
