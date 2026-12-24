use crate::helpers::*;
use crate::ids::SHADOW_ALLEY_DENIZEN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Shadow Alley Denizen: Whenever another black creature you control enters, target creature gains intimidate until end of turn. (It can't be blocked except by artifact creatures and/or creatures that share a color with it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHADOW_ALLEY_DENIZEN,
        "Shadow Alley Denizen",
        "{B}",
        &["Vampire", "Rogue"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().color(Color::Black).other()),
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Intimidate),
        )
        .with_text("Whenever another black creature you control enters, target creature gains intimidate until end of turn. (It can't be blocked except by artifact creatures and/or creatures that share a color with it.)"),
    )
}
