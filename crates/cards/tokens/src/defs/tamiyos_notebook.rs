use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

/// "Tamiyo's Notebook, a legendary colorless Book artifact token with 'Spells
/// you cast cost {2} less to cast' and '{T}: Draw a card.'"
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Tamiyo's Notebook", &["Book"])
        .legendary()
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell(),
            amount: 2,
            per: None,
        }))
        .with_ability(
            Ability::activated(vec![Cost::Tap], vec![], Effect::draw(1))
                .with_text("{T}: Draw a card."),
        )
}
