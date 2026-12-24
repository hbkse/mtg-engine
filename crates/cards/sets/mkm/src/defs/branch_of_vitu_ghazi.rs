use crate::helpers::*;
use crate::ids::BRANCH_OF_VITU_GHAZI;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Colorless;

// Branch of Vitu-Ghazi: {T}: Add {C}.
// Disguise {3} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
// When this land is turned face up, add two mana of any one color. Until end of turn, you don't lose this mana as steps and phases end.
pub fn card() -> CardDefinition {
    CardDefinition::land(BRANCH_OF_VITU_GHAZI, "Branch of Vitu-Ghazi")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(Ability::disguise("{3}"))
        .with_ability(
            Ability::triggered(
                Trigger::turned_face_up(),
                vec![],
                Effect::ProduceMana {
                    mana: ManaProduce::Choice {
                        options: ANY_COLOR.to_vec(),
                        count: 2,
                    },
                    restriction: None,
                    rider: None,
                    persistent: true,
                },
            )
            .with_text("When this land is turned face up, add two mana of any one color. Until end of turn, you don't lose this mana as steps and phases end."),
        )
}
