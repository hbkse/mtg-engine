use crate::ids::CARRION_IMP;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Carrion Imp: Flying
// When this creature enters, you may exile target creature card from a graveyard. If you do, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CARRION_IMP, "Carrion Imp", "{3}{B}", &["Imp"], 2, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                )],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::exile(Objects::Target(0)),
                        Effect::gain_life(2),
                    ])),
                },
            )
            .with_text("When this creature enters, you may exile target creature card from a graveyard. If you do, you gain 2 life."),
        )
}
