use crate::helpers::*;
use crate::ids::THREE_STEPS_AHEAD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Three Steps Ahead: Spree (Choose one or more additional costs.)
// + {1}{U} — Counter target spell.
// + {3} — Create a token that's a copy of target artifact or creature you control.
// + {2} — Draw two cards, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THREE_STEPS_AHEAD, "Three Steps Ahead", "{U}").spree(vec![
        ("{1}{U}", vec![TargetSpec::spell()], Effect::counter(0)),
        (
            "{3}",
            vec![TargetSpec::object(artifact_or_creature().you_control())],
            Effect::CreateTokenCopies {
                attached_to: None,
                of: Objects::Target(0),
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: Default::default(),
                tapped: false,
            },
        ),
        (
            "{2}",
            vec![],
            Effect::seq(vec![Effect::draw(2), discard(1)]),
        ),
    ])
}
