use crate::helpers::*;
use crate::ids::RISONA_ASARI_COMMANDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Risona, Asari Commander: Haste
// Whenever Risona deals combat damage to a player, if it doesn't have an indestructible counter on it, put an indestructible counter on it.
// Whenever combat damage is dealt to you, remove an indestructible counter from Risona.
pub fn card() -> CardDefinition {
    let indestructible = || named("indestructible");
    CardDefinition::creature(
        RISONA_ASARI_COMMANDER,
        "Risona, Asari Commander",
        "{1}{R}{W}",
        &["Human", "Samurai"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_deals_combat_damage_to_player(),
            Condition::Not(Box::new(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().with_counter(indestructible()),
            })),
            vec![],
            put_counters(Objects::This, indestructible(), 1),
        )
        .with_text("Whenever Risona deals combat damage to a player, if it doesn't have an indestructible counter on it, put an indestructible counter on it."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::player_dealt_damage(Who::You, Some(true)),
            vec![],
            Effect::RemoveCounters {
                from: Objects::This,
                counter: indestructible(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever combat damage is dealt to you, remove an indestructible counter from Risona."),
    )
}
