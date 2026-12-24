use crate::helpers::*;
use crate::ids::MIDNIGHT_REAPER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Midnight Reaper: Whenever a nontoken creature you control dies, this creature deals 1 damage to you and you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIDNIGHT_REAPER,
        "Midnight Reaper",
        "{2}{B}",
        &["Zombie", "Knight"],
        3,
        2,
    )
    .with_ability(Ability::triggered(
        Trigger::dies(creatures_you_control().token(false)),
        vec![],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Controller),
                amount: Amount::Fixed(1),
            },
            Effect::draw(1),
        ]),
    ).with_text("Whenever a nontoken creature you control dies, this creature deals 1 damage to you and you draw a card."))
}
