use crate::ids::ZEFRAM_COCHRANE_WARP_PIONEER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::mechanics::station::charge;
use mtg_engine_core::target::ObjectFilter;

// Zefram Cochrane, Warp Pioneer: You may look at the top card of your library any time.
// Once during each of your turns, you may cast an artifact spell from the top of your library.
// Spacecraft you control enter with two additional charge counters on them.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZEFRAM_COCHRANE_WARP_PIONEER,
        "Zefram Cochrane, Warp Pioneer",
        "{2}{U}",
        &["Human", "Pilot"],
        2,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_library()
            .you_control()
            .with_type(CardType::Artifact)
            .top_of_library(),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: Some(Condition::All(vec![
            Condition::YourTurn,
            Condition::PermissionUnusedThisTurn,
        ])),
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::permanent()
            .subtype("Spacecraft")
            .you_control(),
        counter: charge(),
        count: Amount::Fixed(2),
        condition: None,
    }))
}
