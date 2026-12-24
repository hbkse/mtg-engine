use crate::helpers::*;
use crate::ids::UNCLAIMED_TERRITORY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::*;

// Unclaimed Territory: As this land enters, choose a creature type.
// {T}: Add {C}.
// {T}: Add one mana of any color. Spend this mana only to cast a creature spell of the chosen type.
pub fn card() -> CardDefinition {
    CardDefinition::land(UNCLAIMED_TERRITORY, "Unclaimed Territory")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            },
            restriction: Some(ManaRestriction {
                other_costs: false,
                equip_abilities: false,
                spells: Some(
                    ObjectFilter::spell()
                        .with_type(CardType::Creature)
                        .chosen_type(),
                ),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
}
