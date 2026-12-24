use crate::helpers::*;
use crate::ids::THE_MIMEOPLASM;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// The Mimeoplasm: As The Mimeoplasm enters, you may exile two creature cards from graveyards. If you do, it enters as a copy of one of those cards with a number of additional +1/+1 counters on it equal to the power of the other card.
pub fn card() -> CardDefinition {
    let exiled = || ObjectFilter::card_in_exile().among(Objects::named("exiled"));
    CardDefinition::creature(
        THE_MIMEOPLASM,
        "The Mimeoplasm",
        "{2}{B}{G}{U}",
        &["Ooze"],
        0,
        0,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::AsEntersChooseObject {
        filter: ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
        optional: true,
        count: 2,
        any_number: false,
        then: Some(Box::new(Effect::seq(vec![
            Effect::exile(Objects::named("chosen")).named("exiled"),
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: exiled(),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("copied"),
            Effect::BecomeCopy {
                what: Objects::This,
                of: Objects::named("copied"),
                except: CopyExceptions::default(),
                keep_this_ability: false,
                until_end_of_turn: false,
            },
            // Rule 614.1c: it enters with them, besides any the card it
            // copies enters with.
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Aggregate {
                    over: Objects::Matching(exiled().other_than(Objects::named("copied"))),
                    what: Aggregate::TotalPower,
                },
            },
        ]))),
    }))
}
