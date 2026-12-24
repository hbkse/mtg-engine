use crate::ids::CYCLOPEAN_GIANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cyclopean Giant: When this creature dies, target land becomes a Swamp. Exile this card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CYCLOPEAN_GIANT,
        "Cyclopean Giant",
        "{2}{B}{B}",
        &["Zombie", "Giant"],
        4,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::seq(vec![
                // Rule 305.7: its land types become Swamp, permanently.
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_subtypes: Some(vec!["Swamp".to_string()]),
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
                // From the graveyard; if the ability doesn't resolve it stays.
                Effect::exile(Objects::This),
            ]),
        )
        .with_text("When this creature dies, target land becomes a Swamp. Exile this card."),
    )
}
