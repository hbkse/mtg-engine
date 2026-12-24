use crate::helpers::*;
use crate::ids::AMBULATORY_EDIFICE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Ambulatory Edifice: When this creature enters, you may pay 2 life. When you do, target creature gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AMBULATORY_EDIFICE,
        "Ambulatory Edifice",
        "{2}{B}",
        &["Phyrexian", "Construct"],
        3,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Mana {
                mana: cost(""),
                life: 2,
            },
            // Rule 603.12: "when you do".
            then: Some(Box::new(Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::creature()],
                effect: Box::new(Effect::pump(0, -1, -1)),
            })),
            otherwise: None,
        })
        .with_text("When this creature enters, you may pay 2 life. When you do, target creature gets -1/-1 until end of turn."),
    )
}
