use crate::helpers::*;
use crate::ids::THIRSTING_AXE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Thirsting Axe: Equipped creature gets +4/+0.
// At the beginning of your end step, if equipped creature didn't deal combat damage to a creature this turn, sacrifice it.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(THIRSTING_AXE, "Thirsting Axe", "{3}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 4, 0))
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::All(vec![
                    one_exists(ObjectFilter::attached()),
                    Condition::Not(Box::new(Condition::Happened {
                        event: EventFilter::new(EventKind::DamageDealt)
                            .source(ObjectFilter::attached())
                            .object(ObjectFilter::creature())
                            .with(EventPredicate::Combat(true)),
                        window: Window::ThisTurn,
                    })),
                ]),
                vec![],
                Effect::sacrifice(Objects::Matching(ObjectFilter::attached().you_control())),
            )
            .with_text("At the beginning of your end step, if equipped creature didn't deal combat damage to a creature this turn, sacrifice it."),
        )
}
