use crate::helpers::*;
use crate::ids::DEVASTATING_ONSLAUGHT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Devastating Onslaught: Create X tokens that are copies of target artifact or creature you control. Those tokens gain haste until end of turn. Sacrifice them at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEVASTATING_ONSLAUGHT, "Devastating Onslaught", "{X}{X}{R}").spell(
        vec![TargetSpec::object(artifact_or_creature().you_control())],
        Effect::seq(vec![
            // Rule 707.2: copies of the target.
            Effect::CreateTokenCopies {
                attached_to: None,
                of: Objects::Target(0),
                count: Amount::X,
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: Default::default(),
                tapped: false,
            }
            .named("created"),
            Effect::gain_keyword(Objects::named("created"), Keyword::Haste),
            // Rule 603.7c: "them" are the tokens this spell created.
            at_next_end_step(Effect::sacrifice(Objects::named("created"))),
        ]),
    )
}
