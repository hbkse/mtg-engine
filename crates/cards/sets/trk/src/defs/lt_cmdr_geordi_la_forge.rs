use crate::ids::LT_CMDR_GEORDI_LA_FORGE;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mechanics::station::charge;
use mtg_engine_core::target::ObjectFilter;

// Lt. Cmdr. Geordi La Forge: If you would put one or more charge counters on an artifact you control, put twice that many charge counters on that artifact instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LT_CMDR_GEORDI_LA_FORGE,
        "Lt. Cmdr. Geordi La Forge",
        "{2}{U}",
        &["Human", "Artificer"],
        3,
        2,
    )
    .legendary()
    // Rules 614.1a / 122.6: "you would put", on an artifact you control.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::CountersPut {
            on: ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
            counter: Some(charge()),
            by: Who::You,
            on_players: None,
        },
        instead: Instead::Double,
    }))
}
