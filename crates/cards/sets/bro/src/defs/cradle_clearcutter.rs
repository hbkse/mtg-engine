use crate::ids::CRADLE_CLEARCUTTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaType::Green;

// Cradle Clearcutter: Prototype {2}{G} — 1/3 (You may cast this spell with different mana cost, color, and size. It keeps its abilities and types.)
// {T}: Add an amount of {G} equal to this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRADLE_CLEARCUTTER,
        "Cradle Clearcutter",
        "{6}",
        &["Golem"],
        3,
        6,
    )
    .also_type(CardType::Artifact)
    .with_prototype("{2}{G}", 1, 3)
    // Rule 605.1a: no target, and it could add mana.
    .with_ability(Ability::mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::ChoiceCounted {
            options: vec![Green],
            count: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            },
        }),
    ))
}
