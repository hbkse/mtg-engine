use crate::helpers::*;
use crate::ids::OROCHI_HATCHERY;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Orochi Hatchery: This artifact enters with X charge counters on it.
// {5}, {T}: Create a 1/1 green Snake creature token for each charge counter on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(OROCHI_HATCHERY, "Orochi Hatchery", "{X}{X}")
.with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("charge"),
            count: Amount::X,
            condition: None,
        }))
.with_ability(Ability::activated(vec![mana("{5}"), Cost::Tap], vec![], Effect::create_tokens_for(PlayerRef::Controller, token("chk", token_ids::SNAKE_1_1_GREEN), charge_counters())).with_text("{5}, {T}: Create a 1/1 green Snake creature token for each charge counter on this artifact."))
}
