use crate::helpers::*;
use crate::ids::MYSTIC_GENESIS;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mystic Genesis: Counter target spell. Create an X/X green Ooze creature token, where X is that spell's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MYSTIC_GENESIS, "Mystic Genesis", "{2}{G}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::counter(0),
            // Rule 608.2h: its mana value as it last existed.
            Effect::sized_tokens(
                token("gtc", token_ids::OOZE_X_X_GREEN),
                Amount::Fixed(1),
                Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::ManaValue,
                },
            ),
        ]),
    )
}
