use crate::ids::SHAKE_THE_FOUNDATIONS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Shake the Foundations: Shake the Foundations deals 1 damage to each creature without flying.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHAKE_THE_FOUNDATIONS, "Shake the Foundations", "{2}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().without_keyword(Keyword::Flying)),
                amount: Amount::Fixed(1),
            },
            Effect::draw(1),
        ]),
    )
}
