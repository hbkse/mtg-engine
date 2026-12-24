use crate::helpers::*;
use crate::ids::HOARDING_OGRE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Hoarding Ogre: Whenever this creature attacks, roll a d20.
// 1—9 | Create a Treasure token.
// 10—19 | Create two Treasure tokens.
// 20 | Create three Treasure tokens.
pub fn card() -> CardDefinition {
    let treasures = |n: u32| Effect::create_tokens(token("afr", token_ids::TREASURE), n);
    CardDefinition::creature(HOARDING_OGRE, "Hoarding Ogre", "{3}{R}", &["Ogre"], 3, 3)
        // Rules 706.1 / 706.3a.
        .with_ability(
            Ability::when_attacks(Effect::roll_die(
                20,
                vec![
                    (1, 9, treasures(1)),
                    (10, 19, treasures(2)),
                    (20, 20, treasures(3)),
                ],
            ))
            .with_text("Whenever this creature attacks, roll a d20."),
        )
}
