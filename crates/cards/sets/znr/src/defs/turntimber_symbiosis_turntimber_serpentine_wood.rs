use crate::ids::TURNTIMBER_SYMBIOSIS_TURNTIMBER_SERPENTINE_WOOD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::*;

// Turntimber Symbiosis: Look at the top seven cards of your library. You may put a creature card from among them onto the battlefield. If that card has mana value 3 or less, it enters with three additional +1/+1 counters on it. Put the rest on the bottom of your library in a random order.
// // Turntimber, Serpentine Wood: As this land enters, you may pay 3 life. If you don't, it enters tapped.
// {T}: Add {G}.
pub fn card() -> CardDefinition {
    let put = |counters: Vec<(CounterKind, Amount)>| Effect::PutOntoBattlefield {
        what: Objects::named("taken"),
        owner_controls: false,
        tapped: false,
        counters,
        under: None,
        attached_to: None,
    };
    CardDefinition::sorcery(
        TURNTIMBER_SYMBIOSIS_TURNTIMBER_SERPENTINE_WOOD,
        "Turntimber Symbiosis",
        "{4}{G}{G}{G}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(7),
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                min: 0,
                max: 1,
                destination: CardDestination::Stay,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            }
            .named("taken"),
            Effect::if_else(
                Condition::Matches {
                    what: Objects::named("taken"),
                    filter: ObjectFilter::in_zone(FilterZone::Any).max_mana_value(3),
                },
                put(vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(3))]),
                put(vec![]),
            ),
        ]),
    )
    .with_modal_back_face(
        CardDefinition::land(
            TURNTIMBER_SYMBIOSIS_TURNTIMBER_SERPENTINE_WOOD,
            "Turntimber, Serpentine Wood",
        )
        .with_ability(Ability::as_enters_choose(
            EnterChoiceKind::PayLifeOrEnterTapped(3),
        ))
        .with_ability(Ability::tap_for_mana(ManaType::Green)),
    )
}
