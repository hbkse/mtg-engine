use crate::helpers::*;
use crate::ids::EMBERSMITH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Embersmith: Whenever you cast an artifact spell, you may pay {1}. If you do, this creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EMBERSMITH, "Embersmith", "{1}{R}", &["Human", "Artificer"], 2, 1)
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Artifact)),
                vec![TargetSpec::any_target()],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::damage(1, 0))),
                    otherwise: None,
                },
            )
            .with_text("Whenever you cast an artifact spell, you may pay {1}. If you do, this creature deals 1 damage to any target."),
        )
}
