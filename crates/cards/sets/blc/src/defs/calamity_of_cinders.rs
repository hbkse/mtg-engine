use crate::ids::CALAMITY_OF_CINDERS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Calamity of Cinders: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Calamity of Cinders deals 6 damage to each untapped creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CALAMITY_OF_CINDERS, "Calamity of Cinders", "{5}{R}{R}")
        .with_keywords(&[Keyword::Convoke])
        .spell(
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().tapped(false)),
                amount: Amount::Fixed(6),
            },
        )
}
