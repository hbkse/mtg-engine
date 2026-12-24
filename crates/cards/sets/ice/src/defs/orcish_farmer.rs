use crate::ids::ORCISH_FARMER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, ForAsLongAs, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Orcish Farmer: {T}: Target land becomes a Swamp until its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ORCISH_FARMER, "Orcish Farmer", "{1}{R}{R}", &["Orc"], 2, 2)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Land),
                )],
                // Rules 305.7 / 611.2a.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::UntilNextUntapStep(None),
                    effect: Box::new(Effect::until_end_of_turn(
                        Objects::Target(0),
                        ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            set_subtypes: Some(vec!["Swamp".to_string()]),
                            ..Default::default()
                        }),
                    )),
                },
            )
            .with_text("{T}: Target land becomes a Swamp until its controller's next untap step."),
        )
}
