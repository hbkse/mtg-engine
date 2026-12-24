use crate::helpers::*;
use crate::ids::LOSHEEL_CLOCKWORK_SCHOLAR;
use mtg_engine_core::ability::{Ability, PreventionAmount, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Losheel, Clockwork Scholar: Prevent all combat damage that would be dealt to attacking artifact creatures you control.
// Whenever one or more artifact creatures you control enter, draw a card. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    let artifact_creatures = || {
        ObjectFilter::creature()
            .with(Predicate::Type(vec![CardType::Artifact]))
            .you_control()
    };
    CardDefinition::creature(
        LOSHEEL_CLOCKWORK_SCHOLAR,
        "Losheel, Clockwork Scholar",
        "{2}{W}",
        &["Elephant", "Artificer"],
        2,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: Some(true),
        to: Some(artifact_creatures().attacking()),
        to_player: None,
        from: None,
        amount: PreventionAmount::All,
        then: None,
    }))
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::OneOrMore(EventFilter::new(EventKind::Entered).object(artifact_creatures())),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever one or more artifact creatures you control enter, draw a card. This ability triggers only once each turn."),
    )
}
