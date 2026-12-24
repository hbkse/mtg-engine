use crate::helpers::*;
use crate::ids::WILDERNESS_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Wilderness Elemental: Trample
// Wilderness Elemental's power is equal to the number of nonbasic lands your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILDERNESS_ELEMENTAL,
        "Wilderness Elemental",
        "{1}{R}{G}",
        &["Elemental"],
        0,
        3,
    )
    .star_pt(true, false)
    .with_keywords(&[Keyword::Trample])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .not_supertype(Supertype::Basic)
                    .opponent_controls(),
            ),
            toughness: Amount::Fixed(3),
        },
    ))
}
