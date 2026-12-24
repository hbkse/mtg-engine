use crate::helpers::*;
use crate::ids::SNOWMELT_STAG;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Snowmelt Stag: Vigilance
// During your turn, this creature has base power and toughness 5/2.
// {5}{U}{U}: This creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SNOWMELT_STAG,
        "Snowmelt Stag",
        "{3}{U}",
        &["Elemental", "Elk"],
        2,
        5,
    )
    .with_keywords(&[Vigilance])
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached_self(),
            changes: CharacteristicChanges {
                set_base_pt: Some((5, 2)),
                ..Default::default()
            },
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{5}{U}{U}")],
            vec![],
            Effect::restrict(Objects::This, Restriction::CantBeBlocked),
        )
        .with_text("{5}{U}{U}: This creature can't be blocked this turn."),
    )
}
