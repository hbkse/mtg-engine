use crate::ids::PUTRID_WARRIOR;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Putrid Warrior: Whenever this creature deals damage, choose one —
// • Each player loses 1 life.
// • Each player gains 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PUTRID_WARRIOR, "Putrid Warrior", "{W}{B}", &["Zombie", "Soldier", "Warrior"], 2, 2).with_ability(
        Ability::triggered_modal(
            // Rule 603.2c: once for all the damage it deals at the same time.
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Anything,
            ),
            None,
            vec![
                (
                    vec![],
                    Effect::LoseLife {
                        player: PlayerRef::EachPlayer,
                        amount: Amount::Fixed(1),
                    },
                ),
                (
                    vec![],
                    Effect::GainLife {
                        player: PlayerRef::EachPlayer,
                        amount: Amount::Fixed(1),
                    },
                ),
            ],
            false,
        )
        .with_text("Whenever this creature deals damage, choose one —\n• Each player loses 1 life.\n• Each player gains 1 life."),
    )
}
