use crate::helpers::*;
use crate::ids::HERALDS_HORN;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Herald's Horn: As this artifact enters, choose a creature type.
// Creature spells you cast of the chosen type cost {1} less to cast.
// At the beginning of your upkeep, look at the top card of your library. If it's a creature card of the chosen type, you may reveal it and put it into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HERALDS_HORN, "Herald's Horn", "{3}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        // `CostReductionBy` judges "of the chosen type" from this artifact.
        .with_ability(Ability::Static(StaticAbility::CostReductionBy {
            spells: ObjectFilter::spell()
                .with_type(CardType::Creature)
                .chosen_type(),
            amount: Amount::Fixed(1),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(1),
                    filter: ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .chosen_type(),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text("At the beginning of your upkeep, look at the top card of your library. If it's a creature card of the chosen type, you may reveal it and put it into your hand."),
        )
}
