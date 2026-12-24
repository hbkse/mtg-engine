use crate::helpers::*;
use crate::ids::LAEZEL_VLAAKITHS_CHAMPION;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;

// Lae'zel, Vlaakith's Champion: If you would put one or more counters on a creature or planeswalker you control or on yourself, put that many plus one of each of those kinds of counters on that permanent or player instead.
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAEZEL_VLAAKITHS_CHAMPION,
        "Lae'zel, Vlaakith's Champion",
        "{2}{W}",
        &["Gith", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::ChooseABackground])
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::counters_put(
            creature_or_planeswalker().you_control(),
            None,
            Who::You,
        )
        .or_players(Who::You),
        instead: Instead::plus(1),
    }))
}
