use crate::ids::MUSHROOM_WATCHDOGS;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mushroom Watchdogs: Sacrifice a Food: Put a +1/+1 counter on this creature. It gains vigilance until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MUSHROOM_WATCHDOGS,
        "Mushroom Watchdogs",
        "{1}{G}",
        &["Dog"],
        2,
        2,
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().subtype("Food").you_control(),
            )],
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(1),
                Effect::gain_keyword(Objects::This, Keyword::Vigilance),
            ]),
        )
        .with_text("Sacrifice a Food: Put a +1/+1 counter on this creature. It gains vigilance until end of turn. Activate only as a sorcery."),
    )
}
