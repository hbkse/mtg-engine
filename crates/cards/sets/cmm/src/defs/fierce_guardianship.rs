use crate::helpers::*;
use crate::ids::FIERCE_GUARDIANSHIP;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fierce Guardianship: If you control a commander, you may cast this spell without paying its mana cost.
// Counter target noncreature spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FIERCE_GUARDIANSHIP, "Fierce Guardianship", "{2}{U}")
        // Rules 118.9 / 903.3: an alternative cost of nothing; anyone's
        // commander will do (the ruling).
        .with_ability(free_if_you_control_a_commander())
        .spell(vec![TargetSpec::noncreature_spell()], Effect::counter(0))
}
