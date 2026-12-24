use crate::ids::UNBLINKING_OBSERVER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Unblinking Observer: {T}: Add {U}. Spend this mana only to pay a disturb cost or cast an instant or sorcery spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNBLINKING_OBSERVER,
        "Unblinking Observer",
        "{1}{U}",
        &["Homunculus"],
        2,
        1,
    )
    // Rules 106.6 / 702.146a: judged by the alternative cost chosen for the
    // spell being cast.
    .with_ability(Ability::mana_ability(
        vec![Cost::Tap],
        Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![ManaType::Blue]),
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().any_of(vec![
                    ObjectFilter::spell().alternative_cost_paid(AlternativeCost::Disturb),
                    ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]),
                ])),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        },
    ))
}
