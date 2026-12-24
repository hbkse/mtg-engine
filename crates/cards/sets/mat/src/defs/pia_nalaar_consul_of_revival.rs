use crate::helpers::*;
use crate::ids::PIA_NALAAR_CONSUL_OF_REVIVAL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Pia Nalaar, Consul of Revival: Thopters you control have haste.
// Whenever you play a land from exile or cast a spell from exile, create a 1/1 colorless Thopter artifact creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PIA_NALAAR_CONSUL_OF_REVIVAL,
        "Pia Nalaar, Consul of Revival",
        "{R}{W}",
        &["Human", "Artificer"],
        2,
        3,
    )
    .legendary()
    .with_ability(Ability::grant(
        ObjectFilter::permanent().subtype("Thopter").you_control(),
        Keyword::Haste,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::On(
                    EventFilter::new(EventKind::LandPlayed)
                        .by(Who::You)
                        .from(FilterZone::Exile),
                ),
                Trigger::casts(Who::You, ObjectFilter::spell().cast_from(FilterZone::Exile)),
            ]),
            vec![],
            Effect::create_tokens(token("mat", token_ids::THOPTER_1_1_COLORLESS), 1),
        )
        .with_text("Whenever you play a land from exile or cast a spell from exile, create a 1/1 colorless Thopter artifact creature token with flying."),
    )
}
