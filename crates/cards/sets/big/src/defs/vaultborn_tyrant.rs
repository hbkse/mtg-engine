use crate::helpers::*;
use crate::ids::VAULTBORN_TYRANT;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Vaultborn Tyrant: Trample
// Whenever this creature or another creature you control with power 4 or greater enters, you gain 3 life and draw a card.
// When this creature dies, if it's not a token, create a token that's a copy of it, except it's an artifact in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAULTBORN_TYRANT,
        "Vaultborn Tyrant",
        "{5}{G}{G}",
        &["Dinosaur"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::enters(
                    ObjectFilter::creature()
                        .you_control()
                        .other()
                        .min_power(4),
                ),
            ]),
            vec![],
            Effect::seq(vec![Effect::gain_life(3), Effect::draw(1)]),
        )
        .with_text("Whenever this creature or another creature you control with power 4 or greater enters, you gain 3 life and draw a card."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_dies(),
            Condition::Not(Box::new(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().token(true),
            })),
            vec![],
            token_copy(
                Objects::This,
                CopyExceptions {
                    add_types: vec![CardType::Artifact],
                    ..Default::default()
                },
            ),
        )
        .with_text("When this creature dies, if it's not a token, create a token that's a copy of it, except it's an artifact in addition to its other types."),
    )
}
