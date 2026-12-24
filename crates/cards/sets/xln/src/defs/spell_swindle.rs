use crate::helpers::*;
use crate::ids::SPELL_SWINDLE;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Spell Swindle: Counter target spell. Create X Treasure tokens, where X is that spell's mana value. (They're artifacts with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPELL_SWINDLE, "Spell Swindle", "{3}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::counter(0),
            // Rule 608.2h: its mana value as it last existed.
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("xln", token_ids::TREASURE),
                Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::ManaValue,
                },
            ),
        ]),
    )
}
