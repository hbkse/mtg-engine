use crate::ids::HADA_SPY_PATROL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Hada Spy Patrol: Level up {2}{U} ({2}{U}: Put a level counter on this. Level up only as a sorcery.)
// LEVEL 1-2
// 2/2
// This creature can't be blocked.
// LEVEL 3+
// 3/3
// Shroud (This creature can't be the target of spells or abilities.)
// This creature can't be blocked.
pub fn card() -> CardDefinition {
    let unblockable = || {
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        })
    };
    CardDefinition::creature(
        HADA_SPY_PATROL,
        "Hada Spy Patrol",
        "{1}{U}",
        &["Human", "Rogue"],
        1,
        1,
    )
    .with_ability(Ability::level_up("{2}{U}"))
    .level_band(1, Some(2), 2, 2, vec![unblockable()])
    .level_band(
        3,
        None,
        3,
        3,
        vec![Ability::Keyword(Keyword::Shroud), unblockable()],
    )
}
