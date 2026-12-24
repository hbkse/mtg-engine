use crate::helpers::ice_age::only_if;
use crate::helpers::*;
use crate::ids::ZURAN_ENCHANTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Zuran Enchanter: {2}{B}, {T}: Target player discards a card. Activate only during your turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZURAN_ENCHANTER,
        "Zuran Enchanter",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        only_if(
            Ability::activated(
                vec![mana("{2}{B}"), Cost::Tap],
                vec![TargetSpec::player()],
                discard_for(1, PlayerRef::Target(0)),
            ),
            Condition::YourTurn,
        )
        .with_text("{2}{B}, {T}: Target player discards a card. Activate only during your turn."),
    )
}
