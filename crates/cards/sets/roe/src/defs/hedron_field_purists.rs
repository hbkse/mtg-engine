use crate::ids::HEDRON_FIELD_PURISTS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hedron-Field Purists: Level up {2}{W} ({2}{W}: Put a level counter on this. Level up only as a sorcery.)
// LEVEL 1-4
// 1/4
// If a source would deal damage to you or a creature you control, prevent 1 of that damage.
// LEVEL 5+
// 2/5
// If a source would deal damage to you or a creature you control, prevent 2 of that damage.
pub fn card() -> CardDefinition {
    let prevent = |n: i32| {
        vec![
            Ability::Static(StaticAbility::Prevent {
                combat: None,
                to: None,
                to_player: Some(Who::You),
                from: None,
                amount: PreventionAmount::N(Amount::Fixed(n)),
                then: None,
            }),
            Ability::Static(StaticAbility::Prevent {
                combat: None,
                to: Some(ObjectFilter::creature().you_control()),
                to_player: None,
                from: None,
                amount: PreventionAmount::N(Amount::Fixed(n)),
                then: None,
            }),
        ]
    };
    CardDefinition::creature(
        HEDRON_FIELD_PURISTS,
        "Hedron-Field Purists",
        "{2}{W}",
        &["Human", "Cleric"],
        0,
        3,
    )
    .with_ability(Ability::level_up("{2}{W}"))
    .level_band(1, Some(4), 1, 4, prevent(1))
    .level_band(5, None, 2, 5, prevent(2))
}
