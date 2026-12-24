use crate::helpers::*;
use crate::ids::MISHRAS_RESEARCH_DESK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

// Mishra's Research Desk: {1}, {T}, Sacrifice this artifact: Exile the top two cards of your library. Choose one of them. Until the end of your next turn, you may play that card.
// Unearth {1}{R} ({1}{R}: Return this card from your graveyard to the battlefield. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MISHRAS_RESEARCH_DESK, "Mishra's Research Desk", "{1}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                may_play_top(2, Some(1), PlayUntil::EndOfYourNextTurn),
            )
            .with_text("{1}, {T}, Sacrifice this artifact: Exile the top two cards of your library. Choose one of them. Until the end of your next turn, you may play that card."),
        )
        .with_ability(Ability::unearth("{1}{R}"))
}
