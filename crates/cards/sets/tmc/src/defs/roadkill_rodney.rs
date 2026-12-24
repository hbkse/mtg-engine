use crate::helpers::*;
use crate::ids::ROADKILL_RODNEY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Roadkill Rodney: Squad {3} (As an additional cost to cast this spell, you may pay {3} any number of times. When this creature enters, create that many tokens that are copies of it.)
// Deathtouch
// Whenever this creature deals combat damage to a player, create a Mutagen token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROADKILL_RODNEY, "Roadkill Rodney", "{2}", &["Robot"], 2, 1)
        .also_type(CardType::Artifact)
        .squad("{3}")
        .with_keywords(&[Keyword::Deathtouch])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::create_tokens(token("tmc", token_ids::MUTAGEN), 1),
            )
            .with_text(
                "Whenever this creature deals combat damage to a player, create a Mutagen token.",
            ),
        )
}
