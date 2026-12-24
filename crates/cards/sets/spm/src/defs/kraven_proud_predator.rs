use crate::ids::KRAVEN_PROUD_PREDATOR;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::target::ObjectFilter;

// Kraven, Proud Predator: Vigilance
// Top of the Food Chain — Kraven's power is equal to the greatest mana value among permanents you control.
// (Top of the Food Chain is an ability word, rule 207.2c.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRAVEN_PROUD_PREDATOR,
        "Kraven, Proud Predator",
        "{1}{R}{G}",
        &["Human", "Warrior", "Villain"],
        0,
        4,
    )
    .star_pt(true, false)
    .legendary()
    .with_keywords(&[Vigilance])
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::permanent().you_control()),
                what: Aggregate::GreatestManaValue,
            },
            toughness: Amount::Fixed(4),
        },
    ))
}
