use crate::helpers::*;
use crate::ids::BASE_CAMP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Base Camp: This land enters tapped.
// {T}: Add {C}.
// {T}: Add one mana of any color. Spend this mana only to cast a Cleric, Rogue, Warrior, or Wizard spell or to activate an ability of a Cleric, Rogue, Warrior, or Wizard.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    let party_types = |base: ObjectFilter| {
        base.any_of(vec![
            any().subtype("Cleric"),
            any().subtype("Rogue"),
            any().subtype("Warrior"),
            any().subtype("Wizard"),
        ])
    };
    CardDefinition::land(BASE_CAMP, "Base Camp")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            },
            restriction: Some(ManaRestriction {
                spells: Some(party_types(ObjectFilter::spell())),
                // "An ability of a Cleric, ...": a permanent (rule 109.2).
                abilities_of: Some(party_types(ObjectFilter::permanent())),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
}
