use crate::helpers::*;
use crate::ids::KHER_KEEP;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Kher Keep: {T}: Add {C}.
// {1}{R}, {T}: Create a 0/1 red Kobold creature token named Kobolds of Kher Keep.
pub fn card() -> CardDefinition {
    CardDefinition::land(KHER_KEEP, "Kher Keep")
        .legendary()
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}"), Cost::Tap],
                vec![],
                Effect::create_tokens(token("tsp", token_ids::KOBOLDS_OF_KHER_KEEP), 1),
            )
            .with_text(
                "{1}{R}, {T}: Create a 0/1 red Kobold creature token named Kobolds of Kher Keep.",
            ),
        )
}
