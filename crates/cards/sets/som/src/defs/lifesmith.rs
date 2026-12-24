use crate::helpers::*;
use crate::ids::LIFESMITH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lifesmith: Whenever you cast an artifact spell, you may pay {1}. If you do, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIFESMITH,
        "Lifesmith",
        "{1}{G}",
        &["Human", "Artificer"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Artifact)),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::gain_life(3))),
                otherwise: None,
            },
        )
        .with_text(
            "Whenever you cast an artifact spell, you may pay {1}. If you do, you gain 3 life.",
        ),
    )
}
