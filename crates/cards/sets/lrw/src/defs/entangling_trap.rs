use crate::ids::ENTANGLING_TRAP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Entangling Trap: Whenever you clash, tap target creature an opponent controls. If you won, that creature doesn't untap during its controller's next untap step. (This ability triggers after the clash ends.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ENTANGLING_TRAP, "Entangling Trap", "{1}{W}").with_ability(
        Ability::triggered(
            Trigger::clashes(Who::You, false),
            vec![TargetSpec::creature().opponent_controls()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::when(
                    Condition::won_triggering_clash(),
                    Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
                ),
            ]),
        )
        .with_text("Whenever you clash, tap target creature an opponent controls. If you won, that creature doesn't untap during its controller's next untap step."),
    )
}
