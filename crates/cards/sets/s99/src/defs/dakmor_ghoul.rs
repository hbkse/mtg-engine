use crate::helpers::*;
use crate::ids::DAKMOR_GHOUL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Dakmor Ghoul: When this creature enters, target opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DAKMOR_GHOUL, "Dakmor Ghoul", "{2}{B}{B}", &["Zombie"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::opponent()],
                Effect::seq(vec![lose(2, PlayerRef::Target(0)), Effect::gain_life(2)]),
            )
            .with_text(
                "When this creature enters, target opponent loses 2 life and you gain 2 life.",
            ),
        )
}
