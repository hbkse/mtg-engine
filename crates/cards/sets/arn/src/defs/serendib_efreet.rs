use crate::ids::SERENDIB_EFREET;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Serendib Efreet: Flying
// At the beginning of your upkeep, this creature deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERENDIB_EFREET,
        "Serendib Efreet",
        "{2}{U}",
        &["Efreet"],
        3,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Controller),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of your upkeep, this creature deals 1 damage to you."),
    )
}
