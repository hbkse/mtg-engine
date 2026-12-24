use crate::ids::CORPSE_APPRAISER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Corpse Appraiser: When this creature enters, exile up to one target creature card from a graveyard. If a card is put into exile this way, look at the top three cards of your library, then put one of those cards into your hand and the rest into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORPSE_APPRAISER,
        "Corpse Appraiser",
        "{U}{B}{R}",
        &["Vampire", "Rogue"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            )
            .optional()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("exiled"),
                        n: 1,
                    },
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::TopOfLibrary(3),
                        filter: ObjectFilter::card_in_library(),
                        min: 1,
                        max: 1,
                        destination: CardDestination::Hand,
                        rest: RestDestination::Graveyard,
                        together: vec![],
                    },
                ),
            ]),
        )
        .with_text("When this creature enters, exile up to one target creature card from a graveyard. If a card is put into exile this way, look at the top three cards of your library, then put one of those cards into your hand and the rest into your graveyard."),
    )
}
