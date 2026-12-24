use crate::helpers::*;
use crate::ids::MAGMAQUAKE;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Magmaquake: Magmaquake deals X damage to each creature without flying and each planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MAGMAQUAKE, "Magmaquake", "{X}{R}{R}").spell(
        vec![],
        // One filter, so a creature planeswalker without flying is dealt
        // X once (rule 120.4d: all at once).
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::creature().without_keyword(Flying),
                planeswalker(),
            ])),
            amount: Amount::X,
        },
    )
}
