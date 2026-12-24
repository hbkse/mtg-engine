use crate::helpers::*;
use crate::ids::IMMERSTURM_SKULLCAIRN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType::Black;
use mtg_engine_core::target::TargetSpec;

// Immersturm Skullcairn: This land enters tapped.
// {T}: Add {B}.
// {1}{B}{R}{R}, {T}, Sacrifice this land: It deals 3 damage to target player. That player discards a card. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::land(IMMERSTURM_SKULLCAIRN, "Immersturm Skullcairn")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(Black))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{1}{B}{R}{R}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::player()],
                Effect::seq(vec![
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::Fixed(3),
                    },
                    discard_for(1, PlayerRef::Target(0)),
                ]),
            )
            .with_text("{1}{B}{R}{R}, {T}, Sacrifice this land: It deals 3 damage to target player. That player discards a card. Activate only as a sorcery."),
        )
}
