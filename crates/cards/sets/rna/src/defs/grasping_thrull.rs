use crate::ids::GRASPING_THRULL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Grasping Thrull: Flying
// When this creature enters, it deals 2 damage to each opponent and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRASPING_THRULL,
        "Grasping Thrull",
        "{3}{W}{B}",
        &["Thrull"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::EachOpponent),
                amount: Amount::Fixed(2),
            },
            Effect::gain_life(2),
        ]))
        .with_text(
            "When this creature enters, it deals 2 damage to each opponent and you gain 2 life.",
        ),
    )
}
