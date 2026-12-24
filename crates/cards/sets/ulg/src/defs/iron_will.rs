use crate::ids::IRON_WILL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Iron Will: Target creature gets +0/+4 until end of turn.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(IRON_WILL, "Iron Will", "{W}")
        .with_ability(Ability::cycling("{2}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::pump(Objects::Target(0), 0, 4),
        )
}
