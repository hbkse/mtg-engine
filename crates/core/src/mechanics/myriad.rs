//! Myriad (rule 702.116): "Whenever this creature attacks, for each opponent
//! other than defending player, you may create a token that's a copy of this
//! creature that's tapped and attacking that player or a planeswalker they
//! control. If one or more tokens are created this way, exile the tokens at
//! end of combat" (702.116a). In a two-player game the only opponent is the
//! defending player (508.5), so the ability triggers, can be responded to,
//! and makes no token as it resolves. Each instance triggers separately
//! (702.116b).

use crate::ability::{Ability, Trigger};
use crate::effect::Effect;

impl Ability {
    /// Myriad (rule 702.116a).
    pub fn myriad() -> Ability {
        Self::triggered(Trigger::this_attacks(), vec![], Effect::seq(vec![]))
            .with_text("Myriad (Whenever this creature attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)")
    }
}
