use crate::helpers::*;
use crate::ids::STERN_JUDGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Stern Judge: {T}: Each player loses 1 life for each Swamp they control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STERN_JUDGE,
        "Stern Judge",
        "{2}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::LoseLife {
                    player: PlayerRef::ThatPlayer,
                    amount: count(
                        ObjectFilter::permanent()
                            .subtype("Swamp")
                            .controlled_by_that_player(),
                    ),
                }),
            },
        )
        .with_text("{T}: Each player loses 1 life for each Swamp they control."),
    )
}
