use crate::ids::SPEAR_SPEWER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Spear Spewer: Defender
// {T}: This creature deals 1 damage to each player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPEAR_SPEWER,
        "Spear Spewer",
        "{R}",
        &["Goblin", "Warrior"],
        0,
        2,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::EachPlayer),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("{T}: This creature deals 1 damage to each player."),
    )
}
