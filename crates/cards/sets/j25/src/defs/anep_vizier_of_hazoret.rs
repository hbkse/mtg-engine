use crate::helpers::*;
use crate::ids::ANEP_VIZIER_OF_HAZORET;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

// Anep, Vizier of Hazoret: Trample
// You may exert Anep as it attacks. When you do, exile the top two cards of your library. Until the end of your next turn, you may play those cards. (An exerted creature won't untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANEP_VIZIER_OF_HAZORET,
        "Anep, Vizier of Hazoret",
        "{2}{R}",
        &["Jackal", "Warrior"],
        4,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::exert_as_it_attacks())
    // Rules 701.43d / 607.2h: the linked "when you do".
    .with_ability(
        Ability::triggered(
            Trigger::exerted_as_it_attacks(),
            vec![],
            may_play_top(2, None, PlayUntil::EndOfYourNextTurn),
        )
        .with_text("When you do, exile the top two cards of your library. Until the end of your next turn, you may play those cards."),
    )
}
