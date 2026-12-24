use crate::helpers::*;
use crate::ids::LOOT_DISPUTE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;

// Loot Dispute: When this enchantment enters, you take the initiative and create a Treasure token.
// Whenever you attack the player who has the initiative, create a Treasure token.
// Loud Ruckus — Whenever you complete a dungeon, create a 5/5 red Dragon creature token with flying.
pub fn card() -> CardDefinition {
    let treasure = || Effect::create_tokens(token("clb", token_ids::TREASURE), 1);
    CardDefinition::enchantment(LOOT_DISPUTE, "Loot Dispute", "{3}{R}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![Effect::take_the_initiative(), treasure()]))
                .with_text("When this enchantment enters, you take the initiative and create a Treasure token."),
        )
        .with_ability(
            Ability::triggered(
                // Rule 508.3b: once, with any number of creatures attacking
                // that player.
                Trigger::On(EventFilter::attacked(Who::You).with(
                    EventPredicate::ObjectAttackedPlayer(PlayerRef::WithInitiative),
                )),
                vec![],
                treasure(),
            )
            .with_text("Whenever you attack the player who has the initiative, create a Treasure token."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::completes_dungeon(Who::You),
                vec![],
                Effect::create_tokens(token("clb", token_ids::DRAGON_5_5_RED), 1),
            )
            .with_text("Loud Ruckus — Whenever you complete a dungeon, create a 5/5 red Dragon creature token with flying."),
        )
}
