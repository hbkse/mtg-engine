use crate::helpers::*;
use crate::ids::NEOFORM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Neoform: As an additional cost to cast this spell, sacrifice a creature.
// Search your library for a creature card with mana value equal to 1 plus the sacrificed creature's mana value, put that card onto the battlefield with an additional +1/+1 counter on it, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NEOFORM, "Neoform", "{G}{U}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![],
            Effect::seq(vec![
                // Rule 701.23: the search of the library.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Library,
                    filter: ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .mana_value_amount(Amount::Plus(
                            Box::new(Amount::Aggregate {
                                over: Objects::PaidForCost,
                                what: Aggregate::TotalManaValue,
                            }),
                            1,
                        )),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Stay,
                    rest: RestDestination::Stay,
                    together: vec![],
                }
                .named("taken"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("taken"),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(1))],
                },
                Effect::Shuffle {
                    player: PlayerRef::Controller,
                },
            ]),
        )
}
