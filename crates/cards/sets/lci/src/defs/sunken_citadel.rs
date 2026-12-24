use crate::helpers::*;
use crate::ids::SUNKEN_CITADEL;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Sunken Citadel: This land enters tapped. As it enters, choose a color.
// {T}: Add one mana of the chosen color.
// {T}: Add two mana of the chosen color. Spend this mana only to activate abilities of land sources.
pub fn card() -> CardDefinition {
    CardDefinition::land(SUNKEN_CITADEL, "Sunken Citadel")
        .with_subtypes(&["Cave"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(tap_mana_ability(Effect::produce(
            ManaProduce::ChosenColor {
                count: Amount::Fixed(1),
            },
        )))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::ChosenColor {
                count: Amount::Fixed(2),
            },
            restriction: Some(ManaRestriction {
                abilities_of: Some(
                    ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land),
                ),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
}
