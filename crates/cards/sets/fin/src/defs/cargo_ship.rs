use crate::helpers::*;
use crate::ids::CARGO_SHIP;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType::Colorless};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Cargo Ship: Flying, vigilance
// {T}: Add {C}. Spend this mana only to cast an artifact spell or activate an ability of an artifact source.
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CARGO_SHIP, "Cargo Ship", "{1}{U}")
        .with_subtypes(&["Vehicle"])
        .with_pt(2, 3)
        .with_keywords(&[Flying, Vigilance])
        // Rule 106.6.
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![Colorless]),
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().with_type(Artifact)),
                abilities_of: Some(ObjectFilter::in_zone(FilterZone::Any).with_type(Artifact)),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
        .with_ability(Ability::crew(1))
}
