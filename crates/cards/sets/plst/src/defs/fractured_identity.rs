use crate::helpers::*;
use crate::ids::FRACTURED_IDENTITY;
use mtg_engine_core::ability::CopyExceptions;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fractured Identity: Exile target nonland permanent. Each player other than its controller creates a token that's a copy of it.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FRACTURED_IDENTITY, "Fractured Identity", "{3}{W}{U}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            // Rule 608.2h: its controller, and what the tokens copy (707.2),
            // are as it last existed on the battlefield.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::when(
                    Condition::Not(Box::new(Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::permanent().controlled_by_that_player(),
                    })),
                    Effect::CreateTokenCopies {
                        tapped: false,
                        of: Objects::Target(0),
                        count: Amount::Fixed(1),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: Some(PlayerRef::ThatPlayer),
                        except: CopyExceptions::default(),
                        attached_to: None,
                    },
                )),
            },
        ]),
    )
}
