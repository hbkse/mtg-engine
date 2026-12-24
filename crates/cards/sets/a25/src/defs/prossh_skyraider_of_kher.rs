use crate::helpers::*;
use crate::ids::PROSSH_SKYRAIDER_OF_KHER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Prossh, Skyraider of Kher: When you cast this spell, create X 0/1 red Kobold creature tokens named Kobolds of Kher Keep, where X is the amount of mana spent to cast it.
// Flying
// Sacrifice another creature: Prossh gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROSSH_SKYRAIDER_OF_KHER,
        "Prossh, Skyraider of Kher",
        "{3}{B}{R}{G}",
        &["Dragon"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("tsr", token_ids::KOBOLDS_OF_KHER_KEEP),
                mana_spent_on(Objects::Triggering),
            ),
        )
        .with_text("When you cast this spell, create X 0/1 red Kobold creature tokens named Kobolds of Kher Keep, where X is the amount of mana spent to cast it."),
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(creatures_you_control().other())],
            vec![],
            Effect::pump_self(1, 0),
        )
        .with_text("Sacrifice another creature: Prossh gets +1/+0 until end of turn."),
    )
}
