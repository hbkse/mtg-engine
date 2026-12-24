//! Tiered (keyword ability 702.183): "Choose one. As an additional cost to
//! cast this spell, pay the cost associated with that mode." A static
//! ability of a modal spell (702.183a), built as the modes of a "choose
//! one" spell each with its cost (`SpellMode::cost`, rule 700.2h), which
//! casting adds to the total cost for the chosen mode (601.2f). The mode is
//! chosen like any mode (`GameAction::cast(..).mode(i)`); a mode's name
//! ("Cure — {0} — ...") isn't rules text.

use crate::ability::{Ability, SpellAbility, SpellMode};
use crate::card::CardDefinition;
use crate::effect::Effect;
use crate::mana::ManaCost;
use crate::target::TargetSpec;

impl CardDefinition {
    /// Tiered (rule 702.183a): the spell's modes, each `(cost, targets,
    /// effect)` with its cost as printed ("{0}", "{3}{W}").
    pub fn tiered(mut self, modes: Vec<(&str, Vec<TargetSpec>, Effect)>) -> Self {
        let modes = modes
            .into_iter()
            .map(|(cost, targets, effect)| SpellMode {
                cost: Some(ManaCost::parse(cost).expect("bad tiered cost")),
                ..SpellMode::new(targets, effect)
            })
            .collect();
        self.abilities
            .push(Ability::Spell(SpellAbility::modal(modes)));
        self
    }
}
