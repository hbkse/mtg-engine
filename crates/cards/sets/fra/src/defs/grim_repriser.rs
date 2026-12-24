use crate::helpers::*;
use crate::ids::GRIM_REPRISER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;

// Grim Repriser: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.) {B}{R}: Return this card from your graveyard to the battlefield with a finality counter on it. Activate only if an opponent has been dealt noncombat damage this turn. (If a creature with a finality counter on it would die, exile it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRIM_REPRISER, "Grim Repriser", "{B}{R}", &["Zombie", "Bard"], 2, 2)
        .with_ability(Ability::prowess())
        .with_ability(graveyard_ability(
            vec![mana("{B}{R}")],
            return_with_finality_counter(),
            Some(Condition::opponent_dealt_noncombat_damage(mtg_engine_core::event::Window::ThisTurn)),
            "{B}{R}: Return this card from your graveyard to the battlefield with a finality counter on it. Activate only if an opponent has been dealt noncombat damage this turn.",
        ))
}
