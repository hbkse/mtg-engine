use crate::ids::BROKEN_CONCENTRATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Broken Concentration: Counter target spell.
// Madness {3}{U} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BROKEN_CONCENTRATION, "Broken Concentration", "{1}{U}{U}")
        .spell(vec![TargetSpec::spell()], Effect::counter(0))
        .with_ability(Ability::madness("{3}{U}"))
}
