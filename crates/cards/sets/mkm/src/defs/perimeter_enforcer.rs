use crate::ids::PERIMETER_ENFORCER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Perimeter Enforcer: Flying, lifelink
// Whenever another Detective you control enters and whenever a Detective you control is turned face up, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PERIMETER_ENFORCER, "Perimeter Enforcer", "{1}{W}", &["Human", "Detective"], 1, 1)
        .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::enters(ObjectFilter::permanent().subtype("Detective").you_control().other()),
                    Trigger::On(
                        EventFilter::new(EventKind::TurnedFaceUp)
                            .object(ObjectFilter::permanent().subtype("Detective").you_control()),
                    ),
                ]),
                vec![],
                Effect::pump_self(1, 1),
            )
            .with_text("Whenever another Detective you control enters and whenever a Detective you control is turned face up, this creature gets +1/+1 until end of turn."),
        )
}
