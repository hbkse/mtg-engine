use crate::ids::ELVISH_FURY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Elvish Fury: Buyback {4} (You may pay an additional {4} as you cast this spell. If you do, put this card into your hand as it resolves.)
// Target creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ELVISH_FURY, "Elvish Fury", "{G}")
        .with_ability(Ability::buyback("{4}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::pump(Objects::Target(0), 2, 2),
        )
}
