use crate::ids::SCAB_CLAN_BERSERKER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Scab-Clan Berserker: Haste
// Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1 counter on it and it becomes renowned.)
// Whenever an opponent casts a noncreature spell, if this creature is renowned, this creature deals 2 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCAB_CLAN_BERSERKER,
        "Scab-Clan Berserker",
        "{1}{R}{R}",
        &["Human", "Berserker"],
        2,
        2,
    )
    .with_keywords(&[Haste])
    .with_ability(Ability::renown(1))
    .with_ability(
        Ability::triggered_if(
            Trigger::casts(Who::Opponent, ObjectFilter::spell().not_type(Creature)),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().renowned(true),
            },
            vec![],
            Effect::damage(2, PlayerRef::Triggering),
        )
        .with_text("Whenever an opponent casts a noncreature spell, if this creature is renowned, this creature deals 2 damage to that player."),
    )
}
