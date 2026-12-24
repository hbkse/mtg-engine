use crate::ids::KUMANOS_BLESSING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Instead;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::ProposedEvent;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::EventKind;
use mtg_engine_core::target::EventRole;
use mtg_engine_core::target::ObjectFilter;

// Kumano's Blessing: Flash
// Enchant creature
// If a creature dealt damage by enchanted creature this turn would die, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        KUMANOS_BLESSING,
        "Kumano's Blessing",
        "{2}{R}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::creature().events_this_turn(
                EventFilter::new(EventKind::DamageDealt).source(ObjectFilter::attached()),
                EventRole::Object,
            ),
        },
        instead: Instead::Exile,
    }))
}
