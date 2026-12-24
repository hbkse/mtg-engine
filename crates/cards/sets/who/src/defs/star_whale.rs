use crate::helpers::creatures_you_control;
use crate::ids::STAR_WHALE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Star Whale: Flying, vigilance
// Other creatures you control have ward {2}.
// Suspend 6—{1}{U} (Rather than cast this card from your hand, you may pay {1}{U} and exile it with six time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. It has haste.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STAR_WHALE,
        "Star Whale",
        "{6}{U}{U}",
        &["Alien", "Whale"],
        8,
        8,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().other(),
        ability: Box::new(Ability::ward("{2}", 0)),
    }))
    .suspend(6, "{1}{U}")
}
