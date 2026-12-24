use crate::helpers::*;
use crate::ids::SPHINX_BONE_WAND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::*;

// Sphinx-Bone Wand: Whenever you cast an instant or sorcery spell, you may put a charge counter on this artifact. If you do, this artifact deals damage equal to the number of charge counters on it to any target.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SPHINX_BONE_WAND, "Sphinx-Bone Wand", "{7}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, instant_or_sorcery_spell()),
            vec![TargetSpec::any_target()],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    put_counters(Objects::This, named("charge"), 1),
                    // "If you do": only when the counter was put on it (not
                    // once it has left the battlefield, per its ruling).
                    Effect::when(
                        Condition::Happened {
                            event: EventFilter::new(EventKind::CountersPut),
                            window: Window::ThisResolution,
                        },
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Target(0),
                            amount: Amount::Quantity {
                                of: Objects::This,
                                what: Quantity::Counters(named("charge")),
                            },
                        },
                    ),
                ])),
            },
        )
        .with_text("Whenever you cast an instant or sorcery spell, you may put a charge counter on this artifact. If you do, this artifact deals damage equal to the number of charge counters on it to any target."),
    )
}
