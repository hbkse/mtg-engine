use crate::ids::GATHERING_STONE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Gathering Stone: As this artifact enters, choose a creature type.
// Spells you cast of the chosen type cost {1} less to cast.
// When this artifact enters and at the beginning of your upkeep, look at the top card of your library. If it's a card of the chosen type, you may reveal it and put it into your hand. If you don't put the card into your hand, you may put it into your graveyard.
pub fn card() -> CardDefinition {
    let look = |filter: ObjectFilter, destination: CardDestination| Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from: CardSource::TopOfLibrary(1),
        filter,
        min: 0,
        max: 1,
        destination,
        rest: RestDestination::Stay,
        together: vec![],
    };
    CardDefinition::artifact(GATHERING_STONE, "Gathering Stone", "{4}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        // `CostReductionBy` judges "of the chosen type" from this artifact.
        .with_ability(Ability::Static(StaticAbility::CostReductionBy {
            spells: ObjectFilter::spell().chosen_type(),
            amount: Amount::Fixed(1),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::this_enters(),
                    Trigger::step_begins(Step::Upkeep, Who::You),
                ]),
                vec![],
                Effect::seq(vec![
                    look(
                        ObjectFilter::card_in_library().chosen_type(),
                        CardDestination::Hand,
                    ).named("taken"),
                    // Only the same card: nothing moved, so it's still on top.
                    Effect::when(
                        Condition::AmountEquals {
                            amount: Amount::named("taken"),
                            n: 0,
                        },
                        look(ObjectFilter::card_in_library(), CardDestination::Graveyard),
                    ),
                ]),
            )
            .with_text("When this artifact enters and at the beginning of your upkeep, look at the top card of your library. If it's a card of the chosen type, you may reveal it and put it into your hand. If you don't put the card into your hand, you may put it into your graveyard."),
        )
}
