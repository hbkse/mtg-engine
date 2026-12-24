use crate::ids::SECOND_HARVEST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Second Harvest: For each token you control, create a token that's a copy of that permanent.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SECOND_HARVEST, "Second Harvest", "{2}{G}{G}").spell(
        vec![],
        // Rule 707.2: each token is copied as it is (the tokens here are
        // fixed as the spell resolves).
        Effect::CreateTokenCopies {
            attached_to: None,
            tapped: false,
            of: Objects::Matching(ObjectFilter::permanent().token(true).you_control()),
            count: Amount::Fixed(1),
            extra: vec![],
            extra_subtypes: vec![],
            player: None,
            except: Default::default(),
        },
    )
}
