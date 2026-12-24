use crate::helpers::*;
use crate::ids::DRAKE_HATCHER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Drake Hatcher: Vigilance, prowess. Whenever this creature deals combat damage to a player, put that many incubation counters on it. Remove three incubation counters from this creature: Create a 2/2 blue Drake creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAKE_HATCHER,
        "Drake Hatcher",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        3,
    )
    .with_keywords(&[Vigilance])
    .with_ability(Ability::prowess())
    .with_ability(Ability::triggered(
        Trigger::this_deals_combat_damage_to_player(),
        vec![],
        Effect::PutCounters {
            on: Objects::This,
            counter: named("incubation"),
            count: Amount::EventAmount,
        },
    ).with_text("Whenever this creature deals combat damage to a player, put that many incubation counters on it."))
    .with_ability(Ability::activated(
        vec![Cost::RemoveCounters {
            counter: named("incubation"),
            count: 3,
        }],
        vec![],
        Effect::create_tokens(
            token("fdn", token_ids::DRAKE_2_2_BLUE),
            1,
        ),
    ).with_text("Remove three incubation counters from this creature: Create a 2/2 blue Drake creature token with flying."))
}
