use crate::ids::TOPIARY_LECTURER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaType::*;

// Topiary Lecturer: Increment (Whenever you cast a spell, if the amount of mana you spent is greater than this creature's power or toughness, put a +1/+1 counter on this creature.)
// {T}: Add an amount of {G} equal to this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOPIARY_LECTURER,
        "Topiary Lecturer",
        "{2}{G}",
        &["Elf", "Druid"],
        1,
        2,
    )
    .with_ability(Ability::increment())
    .with_ability(Ability::Activated(ActivatedAbility {
        // Rule 605.1a: no target, and it could add mana.
        mana_ability: true,
        ..ActivatedAbility::new(
            vec![Cost::Tap],
            vec![],
            Effect::produce(ManaProduce::ChoiceCounted {
                options: vec![Green],
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            }),
        )
    }))
}
