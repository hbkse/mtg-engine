use crate::ids::MELETIS_ASTRONOMER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Meletis Astronomer: Heroic — Whenever you cast a spell that targets this creature, look at the top three cards of your library. You may reveal an enchantment card from among them and put it into your hand. Put the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MELETIS_ASTRONOMER,
        "Meletis Astronomer",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(3),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Enchantment),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                Effect::PutIntoLibrary {
                    what: Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Minus(
                            Box::new(Amount::Fixed(3)),
                            Box::new(Amount::named("taken")),
                        )),
                    },
                    position: LibraryPosition::BottomInAnyOrder,
                },
            ]),
        )
        .with_text("Heroic — Whenever you cast a spell that targets this creature, look at the top three cards of your library. You may reveal an enchantment card from among them and put it into your hand. Put the rest on the bottom of your library in any order."),
    )
}
