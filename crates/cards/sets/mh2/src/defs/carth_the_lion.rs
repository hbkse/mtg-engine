use crate::ids::CARTH_THE_LION;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Carth the Lion: Whenever Carth enters or a planeswalker you control dies, look at the top seven cards of your library. You may reveal a planeswalker card from among them and put it into your hand. Put the rest on the bottom of your library in a random order. Planeswalkers' loyalty abilities you activate cost an additional [+1] to activate.
pub fn card() -> CardDefinition {
    let text = "Whenever Carth enters or a planeswalker you control dies, look at the top seven cards of your library. You may reveal a planeswalker card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.";
    CardDefinition::creature(
        CARTH_THE_LION,
        "Carth the Lion",
        "{2}{B}{G}",
        &["Human", "Warrior"],
        3,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], look_for_a_planeswalker())
            .with_text(text),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::permanent()
                    .with_type(CardType::Planeswalker)
                    .you_control(),
            ),
            vec![],
            look_for_a_planeswalker(),
        )
        .with_text(text),
    )
    // Rule 606.5.
    .with_ability(Ability::Static(StaticAbility::AdditionalLoyaltyCost(1)))
}

fn look_for_a_planeswalker() -> Effect {
    Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from: CardSource::TopOfLibrary(7),
        filter: ObjectFilter::card_in_library().with_type(CardType::Planeswalker),
        min: 0,
        max: 1,
        destination: CardDestination::Hand,
        rest: RestDestination::BottomOfLibraryRandomOrder,
        together: vec![],
    }
}
