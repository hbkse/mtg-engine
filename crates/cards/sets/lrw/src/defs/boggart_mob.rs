use crate::helpers::*;
use crate::ids::BOGGART_MOB;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Boggart Mob: Champion a Goblin (When this enters, sacrifice it unless you exile another Goblin you control. When this leaves the battlefield, that card returns to the battlefield.)
// Whenever a Goblin you control deals combat damage to a player, you may create a 1/1 black Goblin Rogue creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOGGART_MOB,
        "Boggart Mob",
        "{3}{B}",
        &["Goblin", "Warrior"],
        5,
        5,
    )
    .champion(ObjectFilter::permanent().subtype("Goblin"), "a Goblin")
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::creature().subtype("Goblin").you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::create_tokens(
                    token("lrw", crate::token_ids::GOBLIN_ROGUE),
                    1,
                )),
            },
        )
        .with_text("Whenever a Goblin you control deals combat damage to a player, you may create a 1/1 black Goblin Rogue creature token."),
    )
}
