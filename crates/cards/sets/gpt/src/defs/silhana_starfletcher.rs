use crate::helpers::*;
use crate::ids::SILHANA_STARFLETCHER;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Silhana Starfletcher: Reach (This creature can block creatures with flying.)
// As this creature enters, choose a color.
// {T}: Add one mana of the chosen color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILHANA_STARFLETCHER,
        "Silhana Starfletcher",
        "{2}{G}",
        &["Elf", "Druid", "Archer"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::ChosenColor { count: 1.into() },
        restriction: None,
        rider: None,
        persistent: false,
    }))
}
