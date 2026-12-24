use crate::helpers::*;
use crate::ids::CELESTIAL_DAWN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Celestial Dawn: Lands you control are Plains.
// Nonland permanents you control are white. The same is true for spells you control and nonland cards you own that aren't on the battlefield.
// You may spend white mana as though it were mana of any color. You may spend other mana only as though it were colorless mana.
pub fn card() -> CardDefinition {
    // Rule 611.3a: a static ability reaches another zone only when its filter names it, so one for each.
    let white = |filter| {
        Ability::Static(StaticAbility::SetCharacteristics {
            filter,
            changes: CharacteristicChanges {
                set_colors: Some(vec![Color::White]),
                ..Default::default()
            },
        })
    };
    let cards_you_own = |zone| {
        white(
            ObjectFilter::in_zone(zone)
                .not_type(CardType::Land)
                .you_own(),
        )
    };
    CardDefinition::enchantment(CELESTIAL_DAWN, "Celestial Dawn", "{1}{W}{W}")
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
            changes: CharacteristicChanges {
                set_subtypes: Some(vec!["Plains".into()]),
                ..Default::default()
            },
        }))
        .with_ability(white(nonland_permanent().you_control()))
        .with_ability(white(ObjectFilter::spell().you_control()))
        // Rule 108.2: a spell cast from a nonland card you own is one that isn't on the battlefield.
        .with_ability(white(ObjectFilter::spell().you_own().represented_by_card()))
        .with_ability(cards_you_own(FilterZone::Hand))
        .with_ability(cards_you_own(FilterZone::Library))
        .with_ability(cards_you_own(FilterZone::Graveyard))
        .with_ability(cards_you_own(FilterZone::Exile))
        .with_ability(Ability::Static(StaticAbility::spend_mana_as_though(
            Some(Color::White),
            None,
        )))
        .with_ability(Ability::Static(StaticAbility::SpendManaOnlyAsColorless {
            except: Some(Color::White),
        }))
}
