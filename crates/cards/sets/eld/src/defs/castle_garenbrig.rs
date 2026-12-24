use crate::helpers::*;
use crate::ids::CASTLE_GARENBRIG;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType::Green};
use mtg_engine_core::target::ObjectFilter;

// Castle Garenbrig: This land enters tapped unless you control a Forest.
// {T}: Add {G}.
// {2}{G}{G}, {T}: Add six {G}. Spend this mana only to cast creature spells or activate abilities of creatures.
pub fn card() -> CardDefinition {
    CardDefinition::land(CASTLE_GARENBRIG, "Castle Garenbrig")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent().subtype("Forest"),
        )))
        .with_ability(Ability::tap_for_mana(Green))
        .with_ability(mana_ability(
            vec![mana("{2}{G}{G}"), Cost::Tap],
            Effect::ProduceMana {
                mana: ManaProduce::Fixed(vec![Green; 6]),
                // Rule 106.6.
                restriction: Some(ManaRestriction {
                    spells: Some(ObjectFilter::spell().with_type(CardType::Creature)),
                    // "Abilities of creatures": on the battlefield (rule 109.2).
                    abilities_of: Some(ObjectFilter::creature()),
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        ))
}
