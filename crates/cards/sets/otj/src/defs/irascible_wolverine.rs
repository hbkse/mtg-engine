use crate::helpers::*;
use crate::ids::IRASCIBLE_WOLVERINE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

// Irascible Wolverine: When this creature enters, exile the top card of your library. Until end of turn, you may play that card.
// Plot {2}{R} (You may pay {2}{R} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRASCIBLE_WOLVERINE,
        "Irascible Wolverine",
        "{2}{R}",
        &["Wolverine"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(may_play_top(1, None, PlayUntil::EndOfTurn)).with_text(
            "When this creature enters, exile the top card of your library. Until end of turn, you may play that card.",
        ),
    )
    .with_ability(Ability::plot("{2}{R}"))
}
