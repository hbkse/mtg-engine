use crate::ids::COALHAULER_SWINE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Coalhauler Swine: Whenever this creature is dealt damage, it deals that much damage to each player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COALHAULER_SWINE,
        "Coalhauler Swine",
        "{4}{R}{R}",
        &["Boar", "Beast"],
        4,
        4,
    )
    .with_ability(
        // Once for all the damage dealt at the same time (rule 603.2c).
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::EachPlayer),
                amount: Amount::EventAmount,
            },
        )
        .with_text(
            "Whenever this creature is dealt damage, it deals that much damage to each player.",
        ),
    )
}
