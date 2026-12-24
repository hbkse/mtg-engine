use crate::ids::FEAR_OF_FALLING;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Fear of Falling: Flying
// Whenever this creature attacks, target creature defending player controls gets -2/-0 and loses flying until your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEAR_OF_FALLING,
        "Fear of Falling",
        "{3}{U}{U}",
        &["Nightmare"],
        4,
        4,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
            )],
            Effect::UntilYourNextTurn(Box::new(Effect::seq(vec![
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::ModifyPowerToughness {
                        power: -2,
                        toughness: 0,
                    },
                    until_end_of_turn: true,
                },
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_keywords: vec![Keyword::Flying],
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            ]))),
        )
        .with_text("Whenever this creature attacks, target creature defending player controls gets -2/-0 and loses flying until your next turn."),
    )
}
