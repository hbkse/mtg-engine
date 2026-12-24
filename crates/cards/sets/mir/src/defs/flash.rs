use crate::ids::FLASH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, ResolutionCost,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Flash: You may put a creature card from your hand onto the battlefield. If you do, sacrifice it unless you pay its mana cost reduced by {2}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLASH, "Flash", "{1}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand().with_type(CardType::Creature),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("taken"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("taken"),
                    n: 1,
                },
                // Rules 118.12 / 118.7a: its mana cost less {2} of generic mana.
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::ManaCostOf {
                        of: Objects::named("taken"),
                        reduced_by: 2,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::sacrifice(Objects::named("taken")))),
                },
            ),
        ]),
    )
}
