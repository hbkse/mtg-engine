use crate::ids::DOPPELGANG;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Doppelgang: For each of X target permanents, create X tokens that are copies of that permanent.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DOPPELGANG, "Doppelgang", "{X}{X}{X}{G}{U}").spell(
        vec![TargetSpec::permanent().exactly(Amount::X)],
        Effect::CreateTokenCopies {
            attached_to: None,
            of: Objects::EachTarget,
            count: Amount::X,
            extra: vec![],
            extra_subtypes: vec![],
            player: None,
            except: Default::default(),
            tapped: false,
        },
    )
}
