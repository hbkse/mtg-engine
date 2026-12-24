use crate::helpers::*;
use crate::ids::MYSTIC_SKULL_MYSTIC_MONSTROSITY;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mystic Skull: {1}, {T}: Add one mana of any color.
// {5}, {T}: Transform this artifact.
// // Mystic Monstrosity: Lands you control have "{T}: Add one mana of any color."
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MYSTIC_SKULL_MYSTIC_MONSTROSITY, "Mystic Skull", "{2}")
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![mana("{1}"), Cost::Tap],
                vec![],
                Effect::produce(ManaProduce::Choice {
                    options: ANY_COLOR.to_vec(),
                    count: 1,
                }),
            )
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{5}"), Cost::Tap],
                vec![],
                Effect::Transform(Objects::This),
            )
            .with_text("{5}, {T}: Transform this artifact."),
        )
        .with_back_face(
            CardDefinition::creature(
                MYSTIC_SKULL_MYSTIC_MONSTROSITY,
                "Mystic Monstrosity",
                "",
                &["Construct"],
                5,
                6,
            )
            .also_type(CardType::Artifact)
            .with_ability(Ability::Static(StaticAbility::GrantAbility {
                filter: ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
                ability: Box::new(Ability::tap_for_mana_of_choice(&ANY_COLOR)),
            })),
        )
}
