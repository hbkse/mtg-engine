use crate::ids::WASP_OF_THE_BITTER_END;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wasp of the Bitter End: Flying
// Whenever you cast a Bolas planeswalker spell, you may sacrifice this creature. If you do, destroy target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WASP_OF_THE_BITTER_END, "Wasp of the Bitter End", "{1}{B}", &["Insect", "Horror"], 2, 1).with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell()
                    .with_type(CardType::Planeswalker)
                    .subtype("Bolas"),
            ),
            vec![TargetSpec::creature()],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::attached_self(),
                },
                then: Some(Box::new(Effect::Destroy(Objects::Target(0)))),
                otherwise: None,
            },
        )
        .with_text("Whenever you cast a Bolas planeswalker spell, you may sacrifice this creature. If you do, destroy target creature."),
    )
}
