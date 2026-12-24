use crate::helpers::*;
use crate::ids::CRUCIBLE_OF_THE_SPIRIT_DRAGON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Crucible of the Spirit Dragon: {T}: Add {C}.
// {1}, {T}: Put a storage counter on this land.
// {T}, Remove X storage counters from this land: Add X mana in any combination of colors. Spend this mana only to cast Dragon spells or activate abilities of Dragons.
pub fn card() -> CardDefinition {
    CardDefinition::land(
        CRUCIBLE_OF_THE_SPIRIT_DRAGON,
        "Crucible of the Spirit Dragon",
    )
    .with_ability(Ability::tap_for_mana(ManaType::Colorless))
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: named("storage"),
                count: Amount::Fixed(1),
            },
        )
        .with_text("{1}, {T}: Put a storage counter on this land."),
    )
    // Rules 107.3a / 605.3b / 106.1a: X is announced as the mana
    // ability is activated, then the color of each mana is chosen.
    // Rule 106.6: the spending restriction; "abilities of Dragons" are
    // those of Dragon permanents (its rulings: not of a Dragon card in
    // another zone).
    .with_ability(mana_ability(
        vec![Cost::Tap, Cost::RemoveXCounters(named("storage"))],
        Effect::ProduceMana {
            mana: ManaProduce::any_combination(Amount::X),
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().subtype("Dragon")),
                abilities_of: Some(ObjectFilter::permanent().subtype("Dragon")),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        },
    ))
}
