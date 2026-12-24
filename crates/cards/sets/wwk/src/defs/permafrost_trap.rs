use crate::helpers::*;
use crate::ids::PERMAFROST_TRAP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::EventKind;
use mtg_engine_core::event::Window;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Permafrost Trap: If an opponent had a green creature enter the battlefield under their control this turn, you may pay {U} rather than pay this spell's mana cost.
// Tap up to two target creatures. Those creatures don't untap during their controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PERMAFROST_TRAP, "Permafrost Trap", "{2}{U}{U}")
        .with_subtypes(&["Trap"])
        .with_ability(Ability::AlternativeCost {
            cost: cost("{U}"),
            condition: Some(Condition::Happened {
                event: EventFilter::new(EventKind::Entered).object(
                    ObjectFilter::creature()
                        .color(Color::Green)
                        .opponent_controls(),
                ),
                window: Window::ThisTurn,
            }),
            additional: vec![],
            spend_only_mana_from: None,
        })
        .spell(
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::seq(vec![
                Effect::Tap(Objects::EachTarget),
                Effect::doesnt_untap_during_next_untap_step(Objects::EachTarget, None),
            ]),
        )
}
