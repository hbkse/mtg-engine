use crate::helpers::*;
use crate::ids::ANIMAL_SANCTUARY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Animal Sanctuary: {T}: Add {C}.
// {2}, {T}: Put a +1/+1 counter on target Bird, Cat, Dog, Goat, Ox, or Snake.
pub fn card() -> CardDefinition {
    let animal = ObjectFilter::permanent()
        .subtype("Bird")
        .subtype("Cat")
        .subtype("Dog")
        .subtype("Goat")
        .subtype("Ox")
        .subtype("Snake");
    CardDefinition::land(ANIMAL_SANCTUARY, "Animal Sanctuary")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::object(animal)],
                plus_one_counter(Objects::Target(0)),
            )
            .with_text(
                "{2}, {T}: Put a +1/+1 counter on target Bird, Cat, Dog, Goat, Ox, or Snake.",
            ),
        )
}
