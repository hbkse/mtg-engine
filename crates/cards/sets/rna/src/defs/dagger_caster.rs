use crate::helpers::*;
use crate::ids::DAGGER_CASTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Dagger Caster: When this creature enters, it deals 1 damage to each opponent and 1 damage to each creature your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAGGER_CASTER,
        "Dagger Caster",
        "{3}{R}",
        &["Lizard", "Rogue"],
        2,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Several(vec![
                DamageTo::Players(PlayerRef::EachOpponent),
                DamageTo::Each(opponents_creatures()),
            ]),
            amount: Amount::Fixed(1),
        })
        .with_text("When this creature enters, it deals 1 damage to each opponent and 1 damage to each creature your opponents control."),
    )
}
