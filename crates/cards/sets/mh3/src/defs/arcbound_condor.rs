use crate::ids::ARCBOUND_CONDOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Arcbound Condor: Flying
// Modular 3 (This creature enters with three +1/+1 counters on it. When it dies, you may put its +1/+1 counters on target artifact creature.)
// Whenever another artifact you control enters, target creature an opponent controls gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARCBOUND_CONDOR, "Arcbound Condor", "{2}{B}{B}", &["Bird"], 0, 0)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying])
        .modular(3)
        .with_ability(
            Ability::triggered(
                Trigger::enters(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control()
                        .other(),
                ),
                vec![TargetSpec::creature().opponent_controls()],
                Effect::pump(0, -1, -1),
            )
            .with_text("Whenever another artifact you control enters, target creature an opponent controls gets -1/-1 until end of turn."),
        )
}
