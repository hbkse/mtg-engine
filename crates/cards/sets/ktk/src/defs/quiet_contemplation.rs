use crate::helpers::*;
use crate::ids::QUIET_CONTEMPLATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Quiet Contemplation: Whenever you cast a noncreature spell, you may pay {1}. If you do, tap target creature an opponent controls and it doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(QUIET_CONTEMPLATION, "Quiet Contemplation", "{2}{U}").with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![TargetSpec::object(opponents_creature())],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana { mana: cost("{1}"), life: 0 },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever you cast a noncreature spell, you may pay {1}. If you do, tap target creature an opponent controls and it doesn't untap during its controller's next untap step."),
    )
}
