use crate::ids::DEFY_GRAVITY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Defy Gravity: Target creature gains flying until end of turn.
// Flashback {U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEFY_GRAVITY, "Defy Gravity", "{U}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_ability(Ability::flashback("{U}"))
}
