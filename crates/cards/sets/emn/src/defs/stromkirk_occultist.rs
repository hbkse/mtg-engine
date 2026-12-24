use crate::helpers::*;
use crate::ids::STROMKIRK_OCCULTIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

// Stromkirk Occultist: Trample
// Whenever this creature deals combat damage to a player, exile the top card of your library. Until end of turn, you may play that card.
// Madness {1}{R} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STROMKIRK_OCCULTIST,
        "Stromkirk Occultist",
        "{2}{R}",
        &["Vampire", "Horror"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            may_play_top(1, None, PlayUntil::EndOfTurn),
        )
        .with_text("Whenever this creature deals combat damage to a player, exile the top card of your library. Until end of turn, you may play that card."),
    )
    .with_ability(Ability::madness("{1}{R}"))
}
