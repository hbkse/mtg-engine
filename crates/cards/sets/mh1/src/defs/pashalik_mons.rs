use crate::helpers::*;
use crate::ids::PASHALIK_MONS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pashalik Mons: Whenever Pashalik Mons or another Goblin you control dies, Pashalik Mons deals 1 damage to any target.
// {3}{R}, Sacrifice a Goblin: Create two 1/1 red Goblin creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PASHALIK_MONS,
        "Pashalik Mons",
        "{2}{R}",
        &["Goblin", "Warrior"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            // Itself whatever it is, any other Goblin (a permanent, not only a creature, 700.4).
            Trigger::dies(
                ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    ObjectFilter::permanent()
                        .subtype("Goblin")
                        .you_control()
                        .other(),
                ]),
            ),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("Whenever Pashalik Mons or another Goblin you control dies, Pashalik Mons deals 1 damage to any target."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{3}{R}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Goblin")),
            ],
            vec![],
            Effect::create_tokens(token("mh1", token_ids::GOBLIN_1_1_RED), 2),
        )
        .with_text("{3}{R}, Sacrifice a Goblin: Create two 1/1 red Goblin creature tokens."),
    )
}
