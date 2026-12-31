use crate::helpers::*;
use crate::ids::BATTLE_CRY_GOBLIN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Battle Cry Goblin: {1}{R}: Goblins you control get +1/+0 and gain haste until end of turn.
// Pack tactics — Whenever this creature attacks, if you attacked with creatures with total power 6 or greater this combat, create a 1/1 red Goblin creature token that's tapped and attacking.
pub fn card() -> CardDefinition {
    // Rule 611.2c: only the Goblins there are as it resolves.
    let goblins = || Objects::Matching(ObjectFilter::permanent().you_control().subtype("Goblin"));
    CardDefinition::creature(
        BATTLE_CRY_GOBLIN,
        "Battle Cry Goblin",
        "{1}{R}",
        &["Goblin"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: goblins(),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(0),
                },
                Effect::gain_keyword(goblins(), Keyword::Haste),
            ]),
        )
        .with_text("{1}{R}: Goblins you control get +1/+0 and gain haste until end of turn."),
    )
    // Rules 207.2c, 603.4.
    .with_ability(
        Ability::triggered_if(
            mtg_engine_core::ability::Trigger::this_attacks(),
            Condition::attacked_with_total_power(6),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("afr", token_ids::GOBLIN_1_1_RED), 1).tokens_tapped().named("created"),
                Effect::PutIntoCombatAttacking(Objects::named("created")),
            ]),
        )
        .with_text("Pack tactics — Whenever this creature attacks, if you attacked with creatures with total power 6 or greater this combat, create a 1/1 red Goblin creature token that's tapped and attacking."),
    )
}
