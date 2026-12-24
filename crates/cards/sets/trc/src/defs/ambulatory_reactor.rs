use crate::helpers::*;
use crate::ids::AMBULATORY_REACTOR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Ambulatory Reactor: Artifact creatures you control have "{T}: Add {C}. Spend this mana only to cast an artifact spell or activate an ability of an artifact source."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AMBULATORY_REACTOR,
        "Ambulatory Reactor",
        "{3}{U}",
        &["Borg"],
        2,
        5,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
        // Rule 106.6.
        ability: Box::new(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![ManaType::Colorless]),
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().with_type(CardType::Artifact)),
                abilities_of: Some(
                    ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
                ),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        })),
    }))
}
