use crate::ids::VORINCLEX_MONSTROUS_RAIDER;
use mtg_engine_core::ability::{Ability, Instead, Keyword::*, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Vorinclex, Monstrous Raider: Trample, haste
// If you would put one or more counters on a permanent or player, put twice that many of each of those kinds of counters on that permanent or player instead.
// If an opponent would put one or more counters on a permanent or player, they put half that many of each of those kinds of counters on that permanent or player instead, rounded down.
pub fn card() -> CardDefinition {
    // Rules 614.1a / 122.6: by who puts them (the rulings), on any
    // permanent or player.
    let put_by = |who| {
        ProposedEvent::counters_put(ObjectFilter::permanent(), None, who).or_players(Who::Any)
    };
    CardDefinition::creature(
        VORINCLEX_MONSTROUS_RAIDER,
        "Vorinclex, Monstrous Raider",
        "{4}{G}{G}",
        &["Phyrexian", "Praetor"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Trample, Haste])
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: put_by(Who::You),
        instead: Instead::Double,
    }))
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: put_by(Who::Opponent),
        instead: Instead::Half { round_up: false },
    }))
}
