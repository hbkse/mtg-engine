use crate::helpers::*;
use crate::ids::KENESSOS_PRIEST_OF_THASSA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Kenessos, Priest of Thassa: If you would scry a number of cards, scry that many cards plus one instead.
// {3}{G/U}: Look at the top card of your library. If it's a Kraken, Leviathan, Octopus, or Serpent creature card, you may put it onto the battlefield. If you don't put the card onto the battlefield, you may put it on the bottom of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KENESSOS_PRIEST_OF_THASSA,
        "Kenessos, Priest of Thassa",
        "{1}{U}",
        &["Merfolk", "Cleric"],
        1,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Scry { who: Who::You },
        instead: Instead::Plus(Amount::Fixed(1)),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{3}{G/U}")],
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(1),
                    filter: ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .any_of(
                            ["Kraken", "Leviathan", "Octopus", "Serpent"]
                                .map(|t| ObjectFilter::card_in_library().subtype(t))
                                .to_vec(),
                        ),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                }
                .named("put"),
                // Only if it wasn't put onto the battlefield: it's still on top.
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::named("put"),
                        n: 0,
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::PutIntoLibrary {
                            what: Objects::TopOfLibrary {
                                of: PlayerRef::Controller,
                                count: Box::new(Amount::Fixed(1)),
                            },
                            position: LibraryPosition::Bottom,
                        }),
                    },
                ),
            ]),
        )
        .with_text("{3}{G/U}: Look at the top card of your library. If it's a Kraken, Leviathan, Octopus, or Serpent creature card, you may put it onto the battlefield. If you don't put the card onto the battlefield, you may put it on the bottom of your library."),
    )
}
