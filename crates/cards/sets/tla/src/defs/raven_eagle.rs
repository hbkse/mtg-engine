use crate::helpers::*;
use crate::ids::RAVEN_EAGLE;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Raven Eagle: Flying
// Whenever this creature enters or attacks, exile up to one target card from a graveyard. If a creature card is exiled this way, create a Clue token. (It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// Whenever you draw your second card each turn, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAVEN_EAGLE, "Raven Eagle", "{2}{B}", &["Bird", "Assassin"], 2, 3)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).optional()],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: count(
                                ObjectFilter::card_in_exile()
                                    .among(Objects::named("exiled"))
                                    .with_type(Creature),
                            ),
                            n: 1,
                        },
                        create_clue(),
                    ),
                ]),
            )
            .with_text("Whenever this creature enters or attacks, exile up to one target card from a graveyard. If a creature card is exiled this way, create a Clue token."),
        )
        .with_ability(
            Ability::triggered(Trigger::draws(Who::You, Some(2)), vec![], drain(1))
                .with_text("Whenever you draw your second card each turn, each opponent loses 1 life and you gain 1 life."),
        )
}
