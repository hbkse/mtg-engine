use crate::helpers::*;
use crate::ids::SECLUDED_COURTYARD;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType::*};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Secluded Courtyard: As this land enters, choose a creature type. {T}: Add {C}. {T}: Add one mana of any color. Spend this mana only to cast a creature spell of the chosen type or activate an ability of a creature source of the chosen type.
pub fn card() -> CardDefinition {
    CardDefinition::land(SECLUDED_COURTYARD, "Secluded Courtyard")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            },
            restriction: Some(ManaRestriction {
                other_costs: false,
                equip_abilities: false,
                spells: Some(ObjectFilter::spell().with_type(Creature).chosen_type()),
                abilities_of: Some(
                    ObjectFilter::in_zone(FilterZone::Any)
                        .with_type(Creature)
                        .chosen_type(),
                ),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
}
