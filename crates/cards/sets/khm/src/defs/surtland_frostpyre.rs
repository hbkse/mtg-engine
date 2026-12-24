use crate::helpers::*;
use crate::ids::SURTLAND_FROSTPYRE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::mana::ManaType::Red;
use mtg_engine_core::target::ObjectFilter;

// Surtland Frostpyre: This land enters tapped.
// {T}: Add {R}.
// {2}{U}{U}{R}, {T}, Sacrifice this land: Scry 2. This land deals 2 damage to each creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::land(SURTLAND_FROSTPYRE, "Surtland Frostpyre")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(Red))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{2}{U}{U}{R}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![
                    Effect::scry(2),
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Each(ObjectFilter::creature()),
                        amount: Amount::Fixed(2),
                    },
                ]),
            )
            .with_text("{2}{U}{U}{R}, {T}, Sacrifice this land: Scry 2. This land deals 2 damage to each creature. Activate only as a sorcery."),
        )
}
