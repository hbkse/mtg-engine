use crate::helpers::*;
use crate::ids::HAPATRA_VIZIER_OF_POISONS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Hapatra, Vizier of Poisons: Whenever Hapatra deals combat damage to a player, you may put a -1/-1 counter on target creature.
// Whenever you put one or more -1/-1 counters on a creature, create a 1/1 green Snake creature token with deathtouch.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HAPATRA_VIZIER_OF_POISONS, "Hapatra, Vizier of Poisons", "{B}{G}", &["Human", "Cleric"], 2, 2).legendary().with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::creature()],
            Effect::Optional { effect: Box::new(put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1)) },
        )
        .with_text("Whenever Hapatra deals combat damage to a player, you may put a -1/-1 counter on target creature."),
    ).with_ability(
        Ability::triggered(
            Trigger::counters_put(ObjectFilter::creature(), CounterKind::MinusOneMinusOne, Who::You),
            vec![],
            Effect::create_tokens(token("akh", token_ids::SNAKE_1_1_GREEN_DEATHTOUCH), 1),
        )
        .with_text("Whenever you put one or more -1/-1 counters on a creature, create a 1/1 green Snake creature token with deathtouch."),
    )
}
