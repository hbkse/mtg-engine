use crate::helpers::*;
use crate::ids::NAHIRI_HEIR_OF_THE_ANCIENTS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, DamageTo, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Nahiri, Heir of the Ancients:
// +1: Create a 1/1 white Kor Warrior creature token. You may attach an Equipment you control to it.
// −2: Look at the top six cards of your library. You may reveal a Warrior or Equipment card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
// −3: Nahiri deals damage to target creature or planeswalker equal to twice the number of Equipment you control.
pub fn card() -> CardDefinition {
    let equipment = || ObjectFilter::permanent().subtype("Equipment").you_control();
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::planeswalker(
        NAHIRI_HEIR_OF_THE_ANCIENTS,
        "Nahiri, Heir of the Ancients",
        "{2}{R}{W}",
        "Nahiri",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("znr", token_ids::KOR_WARRIOR), 1).named("created"),
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: equipment(),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }.named("chosen"),
                Effect::Attach {
                    what: Objects::named("chosen"),
                    to: Objects::Matching(
                        ObjectFilter::creature().token(true).among(Objects::named("created")),
                    ),
                },
            ]),
        )
        .with_text("+1: Create a 1/1 white Kor Warrior creature token. You may attach an Equipment you control to it."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(6),
                filter: ObjectFilter::card_in_library().any_of(vec![
                    any().subtype("Warrior"),
                    any().subtype("Equipment"),
                ]),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
        .with_text("\u{2212}2: Look at the top six cards of your library. You may reveal a Warrior or Equipment card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::object(creature_or_planeswalker())],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Scaled(Box::new(count(equipment())), 2),
            },
        )
        .with_text("\u{2212}3: Nahiri deals damage to target creature or planeswalker equal to twice the number of Equipment you control."),
    )
}
