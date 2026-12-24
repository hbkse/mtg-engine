use crate::ids::GALE_FORCE;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Gale Force: Gale Force deals 5 damage to each creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GALE_FORCE, "Gale Force", "{4}{G}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature().with_keyword(Flying)),
            amount: Amount::Fixed(5),
        },
    )
}
