use crate::ids::SAMURAI_OF_THE_PALE_CURTAIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Instead;
use mtg_engine_core::ability::ProposedEvent;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Samurai of the Pale Curtain: Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
// If a permanent would be put into a graveyard, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAMURAI_OF_THE_PALE_CURTAIN,
        "Samurai of the Pale Curtain",
        "{W}{W}",
        &["Fox", "Samurai"],
        2,
        2,
    )
    .with_ability(Ability::bushido(1))
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::permanent(),
        },
        instead: Instead::Exile,
    }))
}
