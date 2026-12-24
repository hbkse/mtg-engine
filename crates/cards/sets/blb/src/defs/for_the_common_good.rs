use crate::helpers::*;
use crate::ids::FOR_THE_COMMON_GOOD;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// For the Common Good: Create X tokens that are copies of target token you control. Then tokens you control gain indestructible until your next turn. You gain 1 life for each token you control.
pub fn card() -> CardDefinition {
    let tokens = || ObjectFilter::permanent().you_control().token(true);
    CardDefinition::sorcery(FOR_THE_COMMON_GOOD, "For the Common Good", "{X}{X}{G}").spell(
        vec![TargetSpec::object(tokens())],
        Effect::seq(vec![
            Effect::CreateTokenCopies {
                attached_to: None,
                of: Objects::Target(0),
                count: Amount::X,
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: Default::default(),
                tapped: false,
            },
            Effect::UntilYourNextTurn(Box::new(Effect::gain_keyword(
                Objects::Matching(tokens()),
                Keyword::Indestructible,
            ))),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: count(tokens()),
            },
        ]),
    )
}
