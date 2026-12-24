use crate::helpers::*;
use crate::ids::ARAUMI_OF_THE_DEAD_TIDE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Araumi of the Dead Tide: {T}, Exile cards from your graveyard equal to the number of opponents you have: Target creature card in your graveyard gains encore until end of turn. The encore cost is equal to its mana cost. (Exile the creature card and pay its mana cost: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARAUMI_OF_THE_DEAD_TIDE,
        "Araumi of the Dead Tide",
        "{1}{U}{B}",
        &["Merfolk", "Wizard"],
        1,
        4,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                // Rule 102.2: in a two-player game you have one opponent.
                Cost::exile_cards(ObjectFilter::card_in_graveyard().you_own(), 1),
            ],
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::gain_ability(Objects::Target(0), Ability::encore_equal_to_mana_cost()),
        )
        .with_text("{T}, Exile cards from your graveyard equal to the number of opponents you have: Target creature card in your graveyard gains encore until end of turn. The encore cost is equal to its mana cost."),
    )
}
