use crate::helpers::*;
use crate::ids::ALTAR_OF_THE_LOST;
use mtg_engine_core::ability::{Ability, KeywordAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Altar of the Lost: This artifact enters tapped.
// {T}: Add two mana in any combination of colors. Spend this mana only to cast spells with flashback from a graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ALTAR_OF_THE_LOST, "Altar of the Lost", "{3}")
        .with_ability(Ability::enters_tapped())
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::AnyCombination {
                count: Amount::Fixed(2),
                options: all_colors(),
                colors_of: None,
            },
            restriction: Some(ManaRestriction {
                spells: Some(
                    ObjectFilter::spell()
                        .with_keyword_ability(KeywordAbility::Flashback, true)
                        .cast_from(FilterZone::Graveyard),
                ),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
}
