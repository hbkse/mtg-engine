use crate::helpers::*;
use crate::ids::CAPTAIN_KIRK_BOLDLY_GOING;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Captain Kirk, Boldly Going: Vigilance
// Spacecraft creatures you control get +3/+3.
// Whenever Captain Kirk enters or attacks, search your library and/or graveyard for a basic land card or a card named Starship Enterprise, reveal it, and put it into your hand. If you search your library this way, shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPTAIN_KIRK_BOLDLY_GOING,
        "Captain Kirk, Boldly Going",
        "{1}{G}{W}{U}",
        &["Human", "Officer"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::anthem(
        creatures_you_control().subtype("Spacecraft"),
        3,
        3,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            // Rules 608.2d, 701.23a: the library, the graveyard or both.
            Effect::search_and_or(vec![CardSource::Library, CardSource::Graveyard], |from| {
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    // Rule 701.23b: only in a hidden zone may the card go unfound.
                    min: u32::from(from == CardSource::Several(vec![CardSource::Graveyard])),
                    from,
                    filter: ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                        ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(CardType::Land)
                            .supertype(Supertype::Basic),
                        ObjectFilter::in_zone(FilterZone::Any).named("Starship Enterprise"),
                    ]),
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                }
            }),
        )
        .with_text("Whenever Captain Kirk enters or attacks, search your library and/or graveyard for a basic land card or a card named Starship Enterprise, reveal it, and put it into your hand. If you search your library this way, shuffle."),
    )
}
