//! Overload (rule 702.96): "Overload [cost]" means "You may choose to pay
//! [cost] rather than pay this spell's mana cost" and "If you chose to pay
//! this spell's overload cost, change its text by replacing all instances
//! of the word 'target' with the word 'each.'" (702.96a), the second a
//! text-changing effect (702.96c, 612).
//!
//! How it's built: the card carries its overloaded version, the spell with
//! "each" for "target" and so no targets (702.96b;
//! `CardDefinition::with_overload`, `Ability::Overload`). It's cast with
//! `AlternativeCost::Overload` and follows cleave's path exactly
//! (`mechanics::cleave`: `begin_casting`, `cost`, `keeps_characteristics`
//! serve every text-changing alternative cost). Its mana value is
//! unchanged (the printed mana cost, 202.3).

use crate::ability::Ability;
use crate::card::CardDefinition;
use crate::effect::Effect;
use crate::mana::ManaCost;

impl CardDefinition {
    /// "Overload [cost]" (rule 702.96a): `effect` is the spell with "each"
    /// in place of "target" (call it after `.spell(..)`); it has no
    /// targets (702.96b).
    pub fn with_overload(self, cost: &str, effect: Effect) -> Self {
        let overloaded = self.with_spell_replaced(vec![], effect);
        self.with_ability(Ability::Overload {
            cost: ManaCost::parse(cost).expect("bad overload cost"),
            overloaded: Box::new(overloaded),
        })
    }
}
