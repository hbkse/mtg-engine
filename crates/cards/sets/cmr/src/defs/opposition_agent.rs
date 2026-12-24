use crate::ids::OPPOSITION_AGENT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ControllerFilter;

// Opposition Agent: Flash
// You control your opponents while they're searching their libraries.
// While an opponent is searching their library, they exile each card they find. You may play those cards for as long as they remain exiled, and you may spend mana as though it were mana of any color to cast them.
pub fn card() -> CardDefinition {
    let opponents = |ability| {
        Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::Opponent,
            ability: Box::new(ability),
        })
    };
    CardDefinition::creature(
        OPPOSITION_AGENT,
        "Opposition Agent",
        "{2}{B}",
        &["Human", "Rogue"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(opponents(StaticAbility::ControlledWhileSearching))
    .with_ability(opponents(StaticAbility::FoundCardsExiled))
}
