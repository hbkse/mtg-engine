use crate::helpers::*;
use crate::ids::KOSEI_PENITENT_WARLORD;
use mtg_engine_core::ability::{Ability, DamageRecipient, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Kosei, Penitent Warlord: As long as Kosei is enchanted, equipped, and has a counter on it, Kosei has "Whenever Kosei deals combat damage to an opponent, you draw that many cards and Kosei deals that much damage to each other opponent."
pub fn card() -> CardDefinition {
    // With two players there's no "other opponent" for the second part.
    let connects = Ability::triggered(
        Trigger::deals_damage(
            ObjectFilter::attached_self(),
            Some(true),
            DamageRecipient::Player(Who::Opponent),
        ),
        vec![],
        Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::EventAmount,
        },
    )
    .with_text("Whenever Kosei deals combat damage to an opponent, you draw that many cards and Kosei deals that much damage to each other opponent.");
    CardDefinition::creature(
        KOSEI_PENITENT_WARLORD,
        "Kosei, Penitent Warlord",
        "{1}{G}{G}",
        &["Ogre", "Samurai"],
        0,
        5,
    )
    .legendary()
    .with_ability(self_static(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::creature()
                .enchanted(true)
                .equipped(true)
                .with_any_counter(),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(connects),
        },
    ))
}
