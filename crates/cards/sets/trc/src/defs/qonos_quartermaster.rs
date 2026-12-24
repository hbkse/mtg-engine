use crate::helpers::*;
use crate::ids::QONOS_QUARTERMASTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Qo'noS Quartermaster: Menace
// Whenever this creature attacks, add one mana of any color. Until end of turn, you don't lose this mana as steps and phases end.
pub fn card() -> CardDefinition {
    CardDefinition::creature(QONOS_QUARTERMASTER, "Qo'noS Quartermaster", "{1}{R}", &["Klingon", "Warrior"], 2, 2)
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::ProduceMana {
                    mana: ManaProduce::Choice {
                        options: all_colors(),
                        count: 1,
                    },
                    restriction: None,
                    rider: None,
                    persistent: true,
                },
            )
            .with_text("Whenever this creature attacks, add one mana of any color. Until end of turn, you don't lose this mana as steps and phases end."),
        )
}
