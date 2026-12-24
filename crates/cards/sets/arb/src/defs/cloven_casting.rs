use crate::helpers::*;
use crate::ids::CLOVEN_CASTING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Cloven Casting: Whenever you cast a multicolored instant or sorcery spell, you may pay {1}. If you do, copy that spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CLOVEN_CASTING, "Cloven Casting", "{5}{U}{R}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, instant_or_sorcery_spell().multicolored()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::copy_spell(Objects::Triggering))),
                otherwise: None,
            },
        )
        .with_text("Whenever you cast a multicolored instant or sorcery spell, you may pay {1}. If you do, copy that spell. You may choose new targets for the copy."),
    )
}
