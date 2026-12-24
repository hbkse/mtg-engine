use crate::ids::SPELL_BLAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spell Blast: Counter target spell with mana value X. (For example, if that spell's mana cost is {3}{U}{U}, X is 5.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPELL_BLAST, "Spell Blast", "{X}{U}").spell(
        // Rule 107.3a: X is the value chosen as this was cast.
        vec![TargetSpec::object(
            ObjectFilter::spell().mana_value_amount(Amount::X),
        )],
        Effect::counter(0),
    )
}
