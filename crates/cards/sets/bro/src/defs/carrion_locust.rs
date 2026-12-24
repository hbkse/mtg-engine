use crate::helpers::*;
use crate::ids::CARRION_LOCUST;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Carrion Locust: Flying
// When this creature enters, exile target card from an opponent's graveyard. If it was a creature card, that player loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CARRION_LOCUST,
        "Carrion Locust",
        "{2}{B}",
        &["Insect", "Horror"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::Opponent),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: count(
                            ObjectFilter::card_in_exile()
                                .among(Objects::named("exiled"))
                                .with_type(CardType::Creature),
                        ),
                        n: 1,
                    },
                    lose(1, PlayerRef::OwnerOfTarget(0)),
                ),
            ]),
        )
        .with_text("When this creature enters, exile target card from an opponent's graveyard. If it was a creature card, that player loses 1 life."),
    )
}
