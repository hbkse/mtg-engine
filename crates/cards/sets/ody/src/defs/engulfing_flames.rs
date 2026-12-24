use crate::ids::ENGULFING_FLAMES;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Engulfing Flames: Engulfing Flames deals 1 damage to target creature. It can't be regenerated this turn.
// Flashback {3}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ENGULFING_FLAMES, "Engulfing Flames", "{R}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::damage(1, 0),
                Effect::restrict(Objects::Target(0), Restriction::CantBeRegenerated),
            ]),
        )
        .with_ability(Ability::flashback("{3}{R}"))
}
