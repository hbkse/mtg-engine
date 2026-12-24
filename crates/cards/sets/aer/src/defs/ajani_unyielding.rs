use crate::helpers::*;
use crate::ids::AJANI_UNYIELDING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, Quantity, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Ajani Unyielding: +2: Reveal the top three cards of your library. Put all nonland permanent cards revealed this way into your hand and the rest on the bottom of your library in any order.
// −2: Exile target creature. Its controller gains life equal to its power.
// −9: Put five +1/+1 counters on each creature you control and five loyalty counters on each other planeswalker you control.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        AJANI_UNYIELDING,
        "Ajani Unyielding",
        "{4}{G}{W}",
        "Ajani",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![],
            Effect::seq(vec![
                Effect::reveal_top(Amount::Fixed(3)),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(3),
                    filter: permanent_card(mtg_engine_core::target::FilterZone::Library)
                        .not_type(CardType::Land),
                    min: u32::MAX,
                    max: u32::MAX,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryAnyOrder,
                    together: vec![],
                },
            ]),
        )
        .with_text("+2: Reveal the top three cards of your library. Put all nonland permanent cards revealed this way into your hand and the rest on the bottom of your library in any order."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                // Its controller and power as it last existed (608.2h).
                Effect::GainLife {
                    player: PlayerRef::ControllerOfTarget(0),
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Power,
                    },
                },
            ]),
        )
        .with_text("−2: Exile target creature. Its controller gains life equal to its power."),
    )
    .with_ability(
        Ability::loyalty(
            -9,
            vec![],
            Effect::seq(vec![
                put_counters(
                    Objects::Matching(creatures_you_control()),
                    CounterKind::PlusOnePlusOne,
                    5,
                ),
                put_counters(
                    Objects::Matching(planeswalkers_you_control().other()),
                    CounterKind::Loyalty,
                    5,
                ),
            ]),
        )
        .with_text("−9: Put five +1/+1 counters on each creature you control and five loyalty counters on each other planeswalker you control."),
    )
}
