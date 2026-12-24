use crate::helpers::*;
use crate::ids::SUNBIRD_STANDARD_SUNBIRD_EFFIGY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::mechanics::craft;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Sunbird Standard: {T}: Add one mana of any color.
// Craft with one or more {5} ({5}, Exile this artifact, Exile one or more other permanents you control and/or cards from your graveyard: Return this card transformed under its owner's control. Craft only as a sorcery.)
// // Sunbird Effigy: Flying, vigilance, haste
// Sunbird Effigy's power and toughness are each equal to the number of colors among the exiled cards used to craft it.
// {T}: For each color among the exiled cards used to craft this creature, add one mana of that color.
pub fn card() -> CardDefinition {
    let colors = || Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::used_to_craft_it()),
        what: Aggregate::DistinctColors,
    };
    CardDefinition::artifact(SUNBIRD_STANDARD_SUNBIRD_EFFIGY, "Sunbird Standard", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
        // Rule 702.167a: any other permanents you control and cards in your
        // graveyard.
        .with_ability(Ability::craft(
            "one or more",
            ObjectFilter::in_zone(FilterZone::Any),
            craft::at_least(1),
            "{5}",
        ))
        .with_back_face(
            CardDefinition::creature(
                SUNBIRD_STANDARD_SUNBIRD_EFFIGY,
                "Sunbird Effigy",
                "",
                &["Bird", "Construct"],
                0,
                0,
            )
            .also_type(CardType::Artifact)
            .star_pt(true, true)
            .with_keywords(&[Keyword::Flying, Keyword::Vigilance, Keyword::Haste])
            // Rules 604.3 / 702.167c.
            .with_ability(Ability::Static(
                StaticAbility::CharacteristicPowerToughness {
                    power: colors(),
                    toughness: colors(),
                },
            ))
            .with_ability(tap_mana_ability(Effect::ProduceMana {
                mana: ManaProduce::EachColorAmong(ObjectFilter::used_to_craft_it()),
                restriction: None,
                rider: None,
                persistent: false,
            })),
        )
}
