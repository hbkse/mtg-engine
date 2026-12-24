use crate::helpers::*;
use crate::ids::SPELL_SNUFF;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Spell Snuff: Counter target spell.
// Fateful hour — If you have 5 or less life, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPELL_SNUFF, "Spell Snuff", "{1}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::when(fateful_hour(), Effect::draw(1)),
        ]),
    )
}
