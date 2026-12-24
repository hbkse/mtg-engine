use crate::ids::LIGHTSHIELD_PARRY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Lightshield Parry: Target creature gets +2/+2 until end of turn.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(LIGHTSHIELD_PARRY, "Lightshield Parry", "{W}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 2, 2))
        .with_ability(Ability::cycling("{2}"))
}
