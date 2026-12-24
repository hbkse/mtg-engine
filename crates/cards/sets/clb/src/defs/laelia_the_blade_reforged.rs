use crate::helpers::*;
use crate::ids::LAELIA_THE_BLADE_REFORGED;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Objects, PlayUntil};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Laelia, the Blade Reforged: Haste
// Whenever Laelia attacks, exile the top card of your library. You may play that card this turn.
// Whenever one or more cards are put into exile from your library and/or your graveyard, put a +1/+1 counter on Laelia.
pub fn card() -> CardDefinition {
    // "From your library and/or your graveyard" is one event however many
    // cards left each (rule 603.2c), so one pattern: from no other zone
    // (400.1; a card doesn't go to exile from the command zone).
    let from_library_or_graveyard = [
        FilterZone::Battlefield,
        FilterZone::Stack,
        FilterZone::Hand,
        FilterZone::Exile,
        FilterZone::Outside,
    ]
    .into_iter()
    .fold(EventFilter::new(EventKind::ZoneChange), |event, zone| {
        event.without(EventPredicate::From(zone))
    });
    CardDefinition::creature(
        LAELIA_THE_BLADE_REFORGED,
        "Laelia, the Blade Reforged",
        "{2}{R}",
        &["Spirit", "Warrior"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::when_attacks(may_play_top(1, None, PlayUntil::EndOfTurn)).with_text(
            "Whenever Laelia attacks, exile the top card of your library. You may play that card this turn.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                from_library_or_graveyard
                    .to(FilterZone::Exile)
                    .object(ObjectFilter::in_zone(FilterZone::Any).you_own()),
            ),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever one or more cards are put into exile from your library and/or your graveyard, put a +1/+1 counter on Laelia."),
    )
}
