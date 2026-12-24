use crate::helpers::mana;
use crate::ids::VORPAL_SWORD;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Vorpal Sword: Equipped creature gets +2/+0 and has deathtouch.
// {5}{B}{B}{B}: Until end of turn, this Equipment gains "Whenever equipped creature deals combat damage to a player, that player loses the game."
// Equip {B}{B}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(VORPAL_SWORD, "Vorpal Sword", "{B}", "{B}{B}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Deathtouch))
        .with_ability(
            Ability::activated(
                vec![mana("{5}{B}{B}{B}")],
                vec![],
                Effect::gain_ability(
                    Objects::This,
                    Ability::triggered(
                        Trigger::deals_damage(
                            ObjectFilter::attached(),
                            Some(true),
                            DamageRecipient::Player(Who::Any),
                        ),
                        vec![],
                        Effect::LoseGame {
                            player: PlayerRef::Triggering,
                        },
                    )
                    .with_text("Whenever equipped creature deals combat damage to a player, that player loses the game."),
                ),
            )
            .with_text("{5}{B}{B}{B}: Until end of turn, this Equipment gains \"Whenever equipped creature deals combat damage to a player, that player loses the game.\""),
        )
}
