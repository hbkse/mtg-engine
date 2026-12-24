use crate::helpers::*;
use crate::ids::GRINNING_IGNUS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Grinning Ignus: {R}, Return this creature to its owner's hand: Add {C}{C}{R}. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRINNING_IGNUS,
        "Grinning Ignus",
        "{2}{R}",
        &["Elemental"],
        2,
        2,
    )
    .with_ability(
        // Rules 605.1a / 602.5d: a mana ability activated only as a sorcery.
        Ability::mana_ability(
            vec![mana("{R}"), Cost::ReturnThisToHand],
            Effect::produce(ManaProduce::Fixed(vec![
                ManaType::Colorless,
                ManaType::Colorless,
                ManaType::Red,
            ])),
        )
        .activate_only_as_sorcery(),
    )
}
