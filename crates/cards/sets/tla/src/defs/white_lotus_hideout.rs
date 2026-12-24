use crate::helpers::*;
use crate::ids::WHITE_LOTUS_HIDEOUT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType::*};
use mtg_engine_core::target::ObjectFilter;

// White Lotus Hideout: {T}: Add {C}.
// {T}: Add one mana of any color. Spend this mana only to cast a Lesson or Shrine spell.
// {1}, {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::land(WHITE_LOTUS_HIDEOUT, "White Lotus Hideout")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            },
            // Rule 106.6: a spending restriction.
            restriction: Some(ManaRestriction {
                other_costs: false,
                equip_abilities: false,
                spells: Some(ObjectFilter::spell().subtype("Lesson").subtype("Shrine")),
                abilities_of: None,
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
        .with_ability(mana_ability(
            vec![mana("{1}"), Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
}
