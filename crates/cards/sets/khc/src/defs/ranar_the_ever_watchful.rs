use crate::helpers::*;
use crate::ids::RANAR_THE_EVER_WATCHFUL;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Ranar the Ever-Watchful: Flying, vigilance
// The first card you foretell each turn costs {0} to foretell.
// Whenever one or more cards are put into exile from your hand or a spell or ability you control exiles one or more permanents from the battlefield, create a 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RANAR_THE_EVER_WATCHFUL,
        "Ranar the Ever-Watchful",
        "{2}{W}{U}",
        &["Spirit", "Warrior"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(Ability::Static(StaticAbility::Foretelling {
        costs_less: 0,
        any_turn: false,
        first_free: true,
    }))
    .with_ability(
        Ability::triggered(
            cards_exiled_from_your_hand_or_permanents_by_you(),
            vec![],
            Effect::create_tokens(token("khm", token_ids::SPIRIT_1_1_WHITE_FLYING), 1),
        )
        .with_text("Whenever one or more cards are put into exile from your hand or a spell or ability you control exiles one or more permanents from the battlefield, create a 1/1 white Spirit creature token with flying."),
    )
}
