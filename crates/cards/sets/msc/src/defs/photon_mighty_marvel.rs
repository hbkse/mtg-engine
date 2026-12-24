use crate::helpers::*;
use crate::ids::PHOTON_MIGHTY_MARVEL;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};

// Photon, Mighty Marvel: Flying
// Whenever Photon deals combat damage to a player, add that much mana of any one color. Until end of turn, you don't lose this mana as steps and phases end.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHOTON_MIGHTY_MARVEL,
        "Photon, Mighty Marvel",
        "{3}{R}",
        &["Human", "Hero"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::ProduceMana {
                mana: ManaProduce::ChoiceCounted {
                    options: ANY_COLOR.to_vec(),
                    count: Amount::EventAmount,
                },
                restriction: None,
                rider: None,
                persistent: true,
            },
        )
        .with_text("Whenever Photon deals combat damage to a player, add that much mana of any one color. Until end of turn, you don't lose this mana as steps and phases end."),
    )
}
