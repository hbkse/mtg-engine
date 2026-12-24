use crate::helpers::*;
use crate::ids::QUIRION_ELVES;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Quirion Elves: As this creature enters, choose a color.
// {T}: Add {G}.
// {T}: Add one mana of the chosen color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUIRION_ELVES,
        "Quirion Elves",
        "{1}{G}",
        &["Elf", "Druid"],
        1,
        1,
    )
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
    .with_ability(Ability::tap_for_mana(ManaType::Green))
    .with_ability(tap_mana_ability(Effect::produce(
        ManaProduce::ChosenColor {
            count: Amount::Fixed(1),
        },
    )))
}
