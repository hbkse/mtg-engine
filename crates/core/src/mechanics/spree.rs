//! Spree (keyword ability 702.172): "Choose one or more modes. As an
//! additional cost to cast this spell, pay the costs associated with those
//! modes." (702.172a). A static ability of a modal spell, built as the
//! modes of a "choose one or more" spell (rule 700.2d: `choose` = every
//! mode, `choose_min` = 1, each mode at most once), each with its cost
//! (`SpellMode::cost`, rule 700.2h), which casting adds to the total cost
//! for every chosen mode (601.2f). Those costs are additional costs, so
//! they're paid whatever pays the mana cost (an alternative cost such as
//! "without paying its mana cost", 118.9), and they don't change the
//! spell's mana value (202.3). The modes are chosen like any modes
//! (`GameAction::cast(..).modes(vec![..])`); the plus signs (702.172b)
//! have no rules meaning.

use crate::ability::{Ability, SpellAbility, SpellMode};
use crate::card::CardDefinition;
use crate::effect::Effect;
use crate::mana::ManaCost;
use crate::target::TargetSpec;

impl CardDefinition {
    /// Spree (rule 702.172a): the spell's modes, each `(cost, targets,
    /// effect)` with its cost as printed after the "+" ("{1}", "{3}{W}{W}").
    pub fn spree(mut self, modes: Vec<(&str, Vec<TargetSpec>, Effect)>) -> Self {
        let modes: Vec<SpellMode> = modes
            .into_iter()
            .map(|(cost, targets, effect)| SpellMode {
                cost: Some(ManaCost::parse(cost).expect("bad spree cost")),
                ..SpellMode::new(targets, effect)
            })
            .collect();
        let n = modes.len() as u32;
        self.abilities.push(Ability::Spell(SpellAbility {
            choose: n,
            choose_min: Some(1),
            ..SpellAbility::modal(modes)
        }));
        self
    }
}
