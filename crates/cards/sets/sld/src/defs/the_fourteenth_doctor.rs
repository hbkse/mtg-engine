use crate::ids::THE_FOURTEENTH_DOCTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::*;

// The Fourteenth Doctor: When you cast this spell, reveal the top fourteen cards of your library. Put all Doctor cards revealed this way into your graveyard and the rest on the bottom of your library in a random order.
// You may have The Fourteenth Doctor enter as a copy of a Doctor card in your graveyard that was put there from your library this turn. If you do, it gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_FOURTEENTH_DOCTOR,
        "The Fourteenth Doctor",
        "{R/G}{W}{U}",
        &["Time Lord", "Doctor"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![],
            Effect::seq(vec![
                Effect::reveal_top(Amount::Fixed(14)),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(14),
                    filter: ObjectFilter::card_in_library().subtype("Doctor"),
                    min: u32::MAX,
                    max: u32::MAX,
                    destination: CardDestination::Graveyard,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            ]),
        )
        .with_text("When you cast this spell, reveal the top fourteen cards of your library. Put all Doctor cards revealed this way into your graveyard and the rest on the bottom of your library in a random order."),
    )
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::card_in_graveyard()
            .you_own()
            .subtype("Doctor")
            .events_this_turn(
                EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Library)
                    .to(FilterZone::Graveyard),
                EventRole::Object,
            ),
        except: CopyExceptions {
            until_end_of_turn: vec![Ability::Keyword(Keyword::Haste)],
            ..Default::default()
        },
        then: None,
    }))
}
