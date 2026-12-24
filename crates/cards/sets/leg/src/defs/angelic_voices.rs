use crate::helpers::*;
use crate::ids::ANGELIC_VOICES;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Angelic Voices: Creatures you control get +1/+1 as long as you control no nonartifact, nonwhite creatures.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ANGELIC_VOICES, "Angelic Voices", "{2}{W}{W}").with_ability(
        Ability::as_long_as(
            Condition::Not(Box::new(one_exists(
                ObjectFilter::creature()
                    .you_control()
                    .not_type(CardType::Artifact)
                    .not_color(Color::White),
            ))),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::creature().you_control(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        ),
    )
}
