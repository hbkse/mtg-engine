use crate::ids::SHARUUM_THE_HEGEMON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sharuum the Hegemon: Flying
// When Sharuum enters, you may return target artifact card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHARUUM_THE_HEGEMON,
        "Sharuum the Hegemon",
        "{3}{W}{U}{B}",
        &["Sphinx"],
        5,
        5,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Artifact)
                    .you_own(),
            )],
            Effect::Optional {
                effect: Box::new(Effect::put_onto_battlefield(Objects::Target(0))),
            },
        )
        .with_text("When Sharuum enters, you may return target artifact card from your graveyard to the battlefield."),
    )
}
