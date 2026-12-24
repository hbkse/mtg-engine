use crate::helpers::*;
use crate::ids::PURPHOROS_GOD_OF_THE_FORGE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Purphoros, God of the Forge: Indestructible
// As long as your devotion to red is less than five, Purphoros isn't a creature. (Each {R} in the mana costs of permanents you control counts toward your devotion to red.)
// Whenever another creature you control enters, Purphoros deals 2 damage to each opponent.
// {2}{R}: Creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PURPHOROS_GOD_OF_THE_FORGE,
        "Purphoros, God of the Forge",
        "{3}{R}",
        &["God"],
        6,
        5,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Indestructible])
    .with_ability(god(vec![Color::Red], 5))
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().you_control().other()),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::EachOpponent),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("Whenever another creature you control enters, Purphoros deals 2 damage to each opponent."),
    )
    .with_ability(
        Ability::activated(vec![mana("{2}{R}")], vec![], pump_team(1, 0))
            .with_text("{2}{R}: Creatures you control get +1/+0 until end of turn."),
    )
}
