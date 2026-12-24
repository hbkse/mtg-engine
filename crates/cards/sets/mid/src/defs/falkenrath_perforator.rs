use crate::ids::FALKENRATH_PERFORATOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Falkenrath Perforator: Whenever this creature attacks, it deals 1 damage to defending player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FALKENRATH_PERFORATOR,
        "Falkenrath Perforator",
        "{1}{R}",
        &["Vampire"],
        2,
        1,
    )
    .with_ability(
        Ability::when_attacks(Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Players(PlayerRef::DefendingPlayer),
            amount: Amount::Fixed(1),
        })
        .with_text("Whenever this creature attacks, it deals 1 damage to defending player."),
    )
}
