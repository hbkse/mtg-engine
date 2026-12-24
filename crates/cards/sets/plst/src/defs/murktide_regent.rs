use crate::helpers::count;
use crate::ids::MURKTIDE_REGENT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Murktide Regent: Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
// Flying
// This creature enters with a +1/+1 counter on it for each instant and sorcery card exiled with it.
// Whenever an instant or sorcery card leaves your graveyard, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    let instant_or_sorcery = [CardType::Instant, CardType::Sorcery];
    CardDefinition::creature(
        MURKTIDE_REGENT,
        "Murktide Regent",
        "{5}{U}{U}",
        &["Dragon"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Delve, Keyword::Flying])
    // Rules 702.66a / 400.7d / 614.1c: "exiled with it" are the cards its
    // delve exiled.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: count(ObjectFilter::exiled_with_delve().any_type(&instant_or_sorcery)),
        condition: None,
    }))
    .with_ability(
        // Once for each card, also when several leave at once (603.2c).
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Graveyard)
                    .object(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .any_type(&instant_or_sorcery)
                            .you_own(),
                    ),
            ),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever an instant or sorcery card leaves your graveyard, put a +1/+1 counter on this creature."),
    )
}
