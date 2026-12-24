use crate::ids::RELMS_SKETCHING;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Relm's Sketching: Create a token that's a copy of target artifact, creature, or land.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RELMS_SKETCHING, "Relm's Sketching", "{2}{U}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
            CardType::Artifact,
            CardType::Creature,
            CardType::Land,
        ]))],
        Effect::CreateTokenCopies {
            attached_to: None,
            tapped: false,
            of: Objects::Target(0),
            count: Amount::Fixed(1),
            extra: vec![],
            extra_subtypes: vec![],
            player: None,
            except: Default::default(),
        },
    )
}
