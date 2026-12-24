use crate::helpers::*;
use crate::ids::ECLIPSED_REALMS;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType::*};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Eclipsed Realms: As this land enters, choose Elemental, Elf, Faerie, Giant, Goblin, Kithkin, Merfolk, or Treefolk.
// {T}: Add {C}.
// {T}: Add one mana of any color. Spend this mana only to cast a spell of the chosen type or activate an ability of a source of the chosen type.
pub fn card() -> CardDefinition {
    CardDefinition::land(ECLIPSED_REALMS, "Eclipsed Realms")
        .with_ability(Ability::as_enters_choose_among(
            EnterChoiceKind::CreatureType,
            &[
                "Elemental",
                "Elf",
                "Faerie",
                "Giant",
                "Goblin",
                "Kithkin",
                "Merfolk",
                "Treefolk",
            ],
        ))
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            },
            restriction: Some(ManaRestriction {
                other_costs: false,
                equip_abilities: false,
                spells: Some(ObjectFilter::spell().chosen_type()),
                abilities_of: Some(ObjectFilter::in_zone(FilterZone::Any).chosen_type()),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
}
