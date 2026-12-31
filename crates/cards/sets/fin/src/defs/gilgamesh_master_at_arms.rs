use crate::ids::GILGAMESH_MASTER_AT_ARMS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Gilgamesh, Master-at-Arms: Whenever Gilgamesh enters or attacks, look at the top six cards of your library. You may put any number of Equipment cards from among them onto the battlefield. Put the rest on the bottom of your library in a random order. When you put one or more Equipment onto the battlefield this way, you may attach one of them to a Samurai you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GILGAMESH_MASTER_AT_ARMS,
        "Gilgamesh, Master-at-Arms",
        "{4}{R}{R}",
        &["Human", "Samurai"],
        6,
        6,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(6),
                    filter: ObjectFilter::card_in_library().subtype("Equipment"),
                    min: 0,
                    max: u32::MAX,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                }.named("taken"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("taken"),
                        n: 1,
                    },
                    Effect::ReflexiveTrigger {
                        targets: vec![],
                        effect: Box::new(Effect::seq(vec![
                            Effect::seq(vec![Effect::ChooseObjects {
                                chooser: PlayerRef::Controller,
                                filter: ObjectFilter::permanent().subtype("Equipment").among(Objects::named("taken")),
                                count: Amount::Fixed(1),
                                add_to_chosen: false,
                                per_type: false,
                                up_to: true,
                                together: vec![],
                            },
                            Effect::ChooseObjects {
                                chooser: PlayerRef::Controller,
                                filter: ObjectFilter::permanent().you_control().subtype("Samurai"),
                                count: Amount::Fixed(1),
                                add_to_chosen: true,
                                per_type: false,
                                up_to: true,
                                together: vec![],
                            }]).named("chosen"),
                            Effect::Attach {
                                what: Objects::Matching(
                                    ObjectFilter::permanent().subtype("Equipment").among(Objects::named("chosen")),
                                ),
                                to: Objects::Matching(
                                    ObjectFilter::permanent().subtype("Samurai").among(Objects::named("chosen")),
                                ),
                            },
                        ])),
                    },
                ),
            ]),
        )
        .with_text("Whenever Gilgamesh enters or attacks, look at the top six cards of your library. You may put any number of Equipment cards from among them onto the battlefield. Put the rest on the bottom of your library in a random order. When you put one or more Equipment onto the battlefield this way, you may attach one of them to a Samurai you control."),
    )
}
