use crate::ids::AJANI_MENTOR_OF_HEROES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ajani, Mentor of Heroes: +1: Distribute three +1/+1 counters among one, two, or three target creatures you control.
// +1: Look at the top four cards of your library. You may reveal an Aura, creature, or planeswalker card from among them and put it into your hand. Put the rest on the bottom of your library in any order.
// −8: You gain 100 life.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        AJANI_MENTOR_OF_HEROES,
        "Ajani, Mentor of Heroes",
        "{3}{G}{W}",
        "Ajani",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::creature().you_control().divided_among_at_most(3, 3)],
            Effect::PutCounters {
                on: Objects::EachTarget,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Listings,
            },
        )
        .with_text("+1: Distribute three +1/+1 counters among one, two, or three target creatures you control."),
    )
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(4),
                filter: ObjectFilter::card_in_library().any_of(vec![
                    ObjectFilter::card_in_library()
                        .any_type(&[CardType::Creature, CardType::Planeswalker]),
                    ObjectFilter::card_in_library().subtype("Aura"),
                ]),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryAnyOrder,
                together: vec![],
            },
        )
        .with_text("+1: Look at the top four cards of your library. You may reveal an Aura, creature, or planeswalker card from among them and put it into your hand. Put the rest on the bottom of your library in any order."),
    )
    .with_ability(
        Ability::loyalty(-8, vec![], Effect::gain_life(100)).with_text("−8: You gain 100 life."),
    )
}
