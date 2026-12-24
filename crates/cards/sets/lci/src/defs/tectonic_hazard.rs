use crate::ids::TECTONIC_HAZARD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Tectonic Hazard: Tectonic Hazard deals 1 damage to each opponent and each creature they control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TECTONIC_HAZARD, "Tectonic Hazard", "{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Several(vec![
                DamageTo::Players(PlayerRef::EachOpponent),
                DamageTo::Each(ObjectFilter::creature().opponent_controls()),
            ]),
            amount: Amount::Fixed(1),
        },
    )
}
