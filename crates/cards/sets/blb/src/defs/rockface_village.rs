use crate::helpers::*;
use crate::ids::ROCKFACE_VILLAGE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Haste};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::{ManaRestriction, ManaType::*};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rockface Village: {T}: Add {C}.
// {T}: Add {R}. Spend this mana only to cast a creature spell.
// {R}, {T}: Target Lizard, Mouse, Otter, or Raccoon you control gets +1/+0 and gains haste until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::land(ROCKFACE_VILLAGE, "Rockface Village")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![Red]),
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().with_type(CardType::Creature)),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{R}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .you_control()
                        .subtype("Lizard")
                        .subtype("Mouse")
                        .subtype("Otter")
                        .subtype("Raccoon"),
                )],
                Effect::seq(vec![
                    Effect::pump(0, 1, 0),
                    Effect::gain_keyword(Objects::Target(0), Haste),
                ]),
            )
            .with_text("{R}, {T}: Target Lizard, Mouse, Otter, or Raccoon you control gets +1/+0 and gains haste until end of turn. Activate only as a sorcery."),
        )
}
