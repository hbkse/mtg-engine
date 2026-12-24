use crate::ids::SEETHING_ANGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Seething Anger: Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into your hand as it resolves.)
// Target creature gets +3/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEETHING_ANGER, "Seething Anger", "{R}")
        .with_ability(Ability::buyback("{3}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::pump(Objects::Target(0), 3, 0),
        )
}
