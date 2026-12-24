use crate::helpers::*;
use crate::ids::DREAD_RIDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Dread Rider: {1}{B}, {T}, Exile a creature card from your graveyard: Target opponent loses 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREAD_RIDER,
        "Dread Rider",
        "{5}{B}",
        &["Spirit", "Knight"],
        3,
        7,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{B}"),
                Cost::Tap,
                Cost::ExileMatching(creature_card_in_your_graveyard()),
            ],
            vec![TargetSpec::opponent()],
            lose(3, PlayerRef::Target(0)),
        )
        .with_text(
            "{1}{B}, {T}, Exile a creature card from your graveyard: Target opponent loses 3 life.",
        ),
    )
}
