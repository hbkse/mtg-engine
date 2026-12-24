use crate::ids::CLEANSING;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, ResolutionCost};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Cleansing: For each land, destroy that land unless any player pays 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CLEANSING, "Cleansing", "{W}{W}{W}").spell(
        vec![],
        Effect::ForEachObject {
            what: Objects::Matching(ObjectFilter::permanent().with_type(CardType::Land)),
            effect: Box::new(Effect::AnyPlayerMayPay {
                cost: ResolutionCost::Mana {
                    mana: ManaCost::default(),
                    life: 1,
                },
                then: None,
                otherwise: Some(Box::new(Effect::Destroy(Objects::Affected))),
            }),
        },
    )
}
