use crate::helpers::*;
use crate::ids::BAKIS_CURSE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Baki's Curse: Baki's Curse deals 2 damage to each creature for each Aura attached to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BAKIS_CURSE, "Baki's Curse", "{2}{U}{U}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature()),
            amount: Amount::Scaled(
                Box::new(count(
                    ObjectFilter::permanent()
                        .subtype("Aura")
                        .attached_to(ObjectFilter::creature().affected()),
                )),
                2,
            ),
        },
    )
}
