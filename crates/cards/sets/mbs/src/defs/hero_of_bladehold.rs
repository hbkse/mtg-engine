use crate::helpers::*;
use crate::ids::HERO_OF_BLADEHOLD;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Hero of Bladehold: Battle cry (Whenever this creature attacks, each other attacking creature gets +1/+0 until end of turn.)
// Whenever this creature attacks, create two 1/1 white Soldier creature tokens that are tapped and attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERO_OF_BLADEHOLD,
        "Hero of Bladehold",
        "{2}{W}{W}",
        &["Human", "Knight"],
        3,
        4,
    )
    .with_ability(Ability::battle_cry())
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("mbs", token_ids::SOLDIER_1_1_WHITE), 2)
                    .tokens_tapped().named("created"),
                // Rule 508.4: attacking the same player or planeswalker.
                Effect::PutIntoCombatAttacking(Objects::named("created")),
            ]),
        )
        .with_text("Whenever this creature attacks, create two 1/1 white Soldier creature tokens that are tapped and attacking."),
    )
}
