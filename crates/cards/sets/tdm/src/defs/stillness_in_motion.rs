use crate::helpers::*;
use crate::ids::STILLNESS_IN_MOTION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Stillness in Motion: At the beginning of your upkeep, mill three cards. Then if your library has no cards in it, exile this enchantment and put five cards from your graveyard on top of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(STILLNESS_IN_MOTION, "Stillness in Motion", "{1}{U}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                },
                Effect::when(
                    Condition::AmountEquals {
                        amount: count(ObjectFilter::card_in_library().you_own()),
                        n: 0,
                    },
                    Effect::seq(vec![
                        Effect::exile(Objects::This),
                        Effect::ChooseCards {
                            chooser: PlayerRef::Controller,
                            from: CardSource::Graveyard,
                            filter: ObjectFilter::card_in_graveyard().you_own(),
                            min: 5,
                            max: 5,
                            destination: CardDestination::TopOfLibrary,
                            rest: RestDestination::Stay,
                            together: vec![],
                        },
                    ]),
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, mill three cards. Then if your library has no cards in it, exile this enchantment and put five cards from your graveyard on top of your library in any order."),
    )
}
