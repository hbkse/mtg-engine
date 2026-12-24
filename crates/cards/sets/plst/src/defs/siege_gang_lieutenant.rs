use crate::helpers::*;
use crate::ids::SIEGE_GANG_LIEUTENANT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Siege-Gang Lieutenant: Lieutenant — At the beginning of combat on your turn, if you control your commander, create two 1/1 red Goblin creature tokens. Those tokens gain haste until end of turn.
// {2}, Sacrifice a Goblin: This creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIEGE_GANG_LIEUTENANT,
        "Siege-Gang Lieutenant",
        "{3}{R}",
        &["Goblin"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            // Rules 903.3 / 603.4: your commander is the one you own.
            you_control_one(ObjectFilter::permanent().commander().you_own()),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("m3c", token_ids::GOBLIN_1_1_RED), 2).named("goblins"),
                Effect::gain_keyword(Objects::named("goblins"), Keyword::Haste),
            ]),
        )
        .with_text("Lieutenant — At the beginning of combat on your turn, if you control your commander, create two 1/1 red Goblin creature tokens. Those tokens gain haste until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Goblin")),
            ],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{2}, Sacrifice a Goblin: This creature deals 1 damage to any target."),
    )
}
