use crate::helpers::*;
use crate::ids::BLOODHUNTER_BAT;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Bloodhunter Bat: Flying
// When this creature enters, target player loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLOODHUNTER_BAT, "Bloodhunter Bat", "{3}{B}", &["Bat"], 2, 2)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::player()],
                Effect::seq(vec![lose(2, PlayerRef::Target(0)), Effect::gain_life(2)]),
            )
            .with_text(
                "When this creature enters, target player loses 2 life and you gain 2 life.",
            ),
        )
}
