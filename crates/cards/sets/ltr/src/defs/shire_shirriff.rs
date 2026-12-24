use crate::helpers::*;
use crate::ids::SHIRE_SHIRRIFF;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Shire Shirriff: Vigilance
// When this creature enters, you may sacrifice a token. When you do, exile target creature an opponent controls until this creature leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHIRE_SHIRRIFF, "Shire Shirriff", "{1}{W}", &["Halfling", "Soldier"], 2, 2)
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent().you_control().token(true),
                },
                // Rules 603.12, 610.3.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(opponents_creature())],
                    effect: Box::new(Effect::Exile {
                        what: Objects::Target(0),
                        until_source_leaves: true,
                    }),
                })),
                otherwise: None,
            },
        )
        .with_text("When this creature enters, you may sacrifice a token. When you do, exile target creature an opponent controls until this creature leaves the battlefield."),
    )
}
