use crate::helpers::*;
use crate::ids::VITASPORE_THALLID;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vitaspore Thallid: At the beginning of your upkeep, put a spore counter on this creature.
// Remove three spore counters from this creature: Create a 1/1 green Saproling creature token.
// Sacrifice a Saproling: Target creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VITASPORE_THALLID,
        "Vitaspore Thallid",
        "{1}{G}",
        &["Fungus"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            put_counters(Objects::This, named("spore"), 1),
        )
        .with_text("At the beginning of your upkeep, put a spore counter on this creature."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::RemoveCounters {
                counter: named("spore"),
                count: 3,
            }],
            vec![],
            Effect::create_tokens(token("plc", token_ids::SAPROLING), 1),
        )
        .with_text("Remove three spore counters from this creature: Create a 1/1 green Saproling creature token."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().subtype("Saproling").you_control(),
            )],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
        )
        .with_text("Sacrifice a Saproling: Target creature gains haste until end of turn."),
    )
}
