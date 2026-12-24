use crate::ids::SPARKMAGES_GAMBIT;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Sparkmage's Gambit: Sparkmage's Gambit deals 1 damage to each of up to two target creatures. Those creatures can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPARKMAGES_GAMBIT, "Sparkmage's Gambit", "{1}{R}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Fixed(1),
            },
            Effect::restrict(Objects::EachTarget, Restriction::CantBlock),
        ]),
    )
}
