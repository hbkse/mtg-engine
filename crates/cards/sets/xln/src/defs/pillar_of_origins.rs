use crate::helpers::*;
use crate::ids::PILLAR_OF_ORIGINS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::*;

// Pillar of Origins: As this artifact enters, choose a creature type.
// {T}: Add one mana of any color. Spend this mana only to cast a creature spell of the chosen type.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PILLAR_OF_ORIGINS, "Pillar of Origins", "{2}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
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
