use crate::helpers::*;
use crate::ids::FURNACE_CELEBRATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Furnace Celebration: Whenever you sacrifice another permanent, you may pay {2}. If you do, this enchantment deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FURNACE_CELEBRATION, "Furnace Celebration", "{1}{R}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::sacrificed(ObjectFilter::permanent().other()),
                vec![TargetSpec::any_target()],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{2}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::damage(2, 0))),
                    otherwise: None,
                },
            )
            .with_text("Whenever you sacrifice another permanent, you may pay {2}. If you do, this enchantment deals 2 damage to any target."),
        )
}
