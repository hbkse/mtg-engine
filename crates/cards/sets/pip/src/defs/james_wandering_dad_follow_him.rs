use crate::helpers::*;
use crate::ids::JAMES_WANDERING_DAD_FOLLOW_HIM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, PlayerRef};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// James, Wandering Dad: {T}: Add {C}{C}. Spend this mana only to activate abilities.
// // Follow Him: Investigate X times. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JAMES_WANDERING_DAD_FOLLOW_HIM,
        "James, Wandering Dad",
        "{2}{U}",
        &["Human", "Scientist"],
        2,
        4,
    )
    .legendary()
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![ManaType::Colorless; 2]),
        restriction: Some(ManaRestriction {
            abilities_of: Some(ObjectFilter::in_zone(FilterZone::Any)),
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
    .with_adventure(
        CardDefinition::instant(JAMES_WANDERING_DAD_FOLLOW_HIM, "Follow Him", "{X}{U}{U}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::investigate_by(PlayerRef::Controller, Amount::X),
            ),
    )
}
