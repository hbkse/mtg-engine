use crate::helpers::*;
use crate::ids::EIVOR_BATTLE_READY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Eivor, Battle-Ready: Vigilance (Attacking doesn't cause this creature to tap.)
// Haste (This creature can attack as soon as it comes under your control.)
// Whenever Eivor attacks, it deals damage equal to the number of Equipment you control to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EIVOR_BATTLE_READY, "Eivor, Battle-Ready", "{3}{R}{W}", &["Human", "Assassin", "Warrior"], 5, 5)
        .legendary()
        .with_keywords(&[Keyword::Vigilance, Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::EachOpponent),
                    amount: count(ObjectFilter::permanent().subtype("Equipment").you_control()),
                },
            )
            .with_text("Whenever Eivor attacks, it deals damage equal to the number of Equipment you control to each opponent."),
        )
}
