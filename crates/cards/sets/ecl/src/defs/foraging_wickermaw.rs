use crate::helpers::*;
use crate::ids::FORAGING_WICKERMAW;
use mtg_engine_core::ability::{Ability, ActivatedAbility};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, ManaProduce, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Foraging Wickermaw: When this creature enters, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// {1}: Add one mana of any color. This creature becomes that color until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORAGING_WICKERMAW,
        "Foraging Wickermaw",
        "{2}",
        &["Scarecrow"],
        1,
        3,
    )
    .also_type(Artifact)
    .with_ability(
        Ability::when_enters(Effect::surveil(1)).with_text("When this creature enters, surveil 1."),
    )
    .with_ability(Ability::Activated(ActivatedAbility {
        mana_ability: true,
        once_per_turn: true,
        ..ActivatedAbility::new(
            vec![mana("{1}")],
            vec![],
            Effect::seq(vec![
                Effect::ProduceMana {
                    mana: ManaProduce::Choice {
                        options: ANY_COLOR.to_vec(),
                        count: 1,
                    },
                    restriction: None,
                    rider: None,
                    persistent: false,
                },
                // Rules 105.3 / 605.3b: the color of the mana it added,
                // chosen as it was activated.
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_chosen_color: true,
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            ]),
        )
    }))
}
