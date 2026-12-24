use crate::helpers::*;
use crate::ids::BURAKOS_PARTY_LEADER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Burakos, Party Leader: Burakos is also a Cleric, Rogue, Warrior, and Wizard.
// Whenever Burakos attacks, defending player loses X life and you create X Treasure tokens, where X is the number of creatures in your party.
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BURAKOS_PARTY_LEADER, "Burakos, Party Leader", "{3}{B}", &["Orc"], 2, 4)
    .legendary()
    .with_keywords(&[Keyword::ChooseABackground])
    .with_ability(Ability::is_also_creature_types(&[
        "Cleric", "Rogue", "Warrior", "Wizard",
    ]))
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::call_amount("x", party_size()),
            Effect::LoseLife {
                player: PlayerRef::DefendingPlayer,
                amount: Amount::named("x"),
            },
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("clb", token_ids::TREASURE),
                Amount::named("x"),
            ),
        ]))
        .with_text("Whenever Burakos attacks, defending player loses X life and you create X Treasure tokens, where X is the number of creatures in your party."),
    )
}
