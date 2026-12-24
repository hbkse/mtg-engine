use crate::helpers::*;
use crate::ids::GO_SHINTAI_OF_HIDDEN_CRUELTY;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Go-Shintai of Hidden Cruelty: Deathtouch
// At the beginning of your end step, you may pay {1}. When you do, destroy target creature with toughness X or less, where X is the number of Shrines you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GO_SHINTAI_OF_HIDDEN_CRUELTY,
        "Go-Shintai of Hidden Cruelty",
        "{3}{B}",
        &["Shrine"],
        2,
        2,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                // Rule 603.12: "When you do". X (the Shrines you control) is
                // read from the game as the target is chosen and checked
                // (608.2b: a number read from the game isn't fixed early).
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(
                        ObjectFilter::creature().max_toughness_amount(shrines_you_control()),
                    )],
                    effect: Box::new(Effect::Destroy(Objects::Target(0))),
                })),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your end step, you may pay {1}. When you do, destroy target creature with toughness X or less, where X is the number of Shrines you control."),
    )
}
