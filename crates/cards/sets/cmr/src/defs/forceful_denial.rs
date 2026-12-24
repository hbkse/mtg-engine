use crate::ids::FORCEFUL_DENIAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Forceful Denial: Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
// Counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FORCEFUL_DENIAL, "Forceful Denial", "{3}{U}{U}")
        .with_ability(Ability::cascade())
        .spell(
            vec![TargetSpec::object(ObjectFilter::spell())],
            Effect::counter(0),
        )
}
