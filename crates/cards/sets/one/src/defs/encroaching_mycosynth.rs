use crate::helpers::*;
use crate::ids::ENCROACHING_MYCOSYNTH;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Encroaching Mycosynth: Nonland permanents you control are artifacts in addition to their other types. The same is true for permanent spells you control and nonland permanent cards you own that aren't on the battlefield.
pub fn card() -> CardDefinition {
    // Rules 205.1b, 613.1d: one static per place the objects can be, like
    // Leyline of Transformation.
    let nonland_permanent_types = [
        CardType::Artifact,
        CardType::Creature,
        CardType::Enchantment,
        CardType::Planeswalker,
        CardType::Battle,
    ];
    let artifact_too = |filter: ObjectFilter| {
        Ability::Static(StaticAbility::SetCharacteristics {
            filter,
            changes: CharacteristicChanges {
                add_types: vec![CardType::Artifact],
                ..Default::default()
            },
        })
    };
    let cards_you_own = |zone: FilterZone| {
        artifact_too(
            ObjectFilter::in_zone(zone)
                .any_type(&nonland_permanent_types)
                .not_type(CardType::Land)
                .you_own(),
        )
    };
    CardDefinition::artifact(ENCROACHING_MYCOSYNTH, "Encroaching Mycosynth", "{3}{U}")
        .with_ability(artifact_too(nonland_permanent().you_control()))
        .with_ability(artifact_too(
            ObjectFilter::spell()
                .any_type(&nonland_permanent_types)
                .you_control(),
        ))
        // Rule 108.2: a spell cast from a card you own is a nonland
        // permanent card you own that isn't on the battlefield.
        .with_ability(artifact_too(
            ObjectFilter::spell()
                .any_type(&nonland_permanent_types)
                .you_own()
                .represented_by_card(),
        ))
        .with_ability(cards_you_own(FilterZone::Hand))
        .with_ability(cards_you_own(FilterZone::Library))
        .with_ability(cards_you_own(FilterZone::Graveyard))
        .with_ability(cards_you_own(FilterZone::Exile))
}
