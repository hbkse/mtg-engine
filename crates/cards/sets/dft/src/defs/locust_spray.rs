use crate::ids::LOCUST_SPRAY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Locust Spray: Target creature gets -1/-1 until end of turn.
// Cycling {B} ({B}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(LOCUST_SPRAY, "Locust Spray", "{B}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -1, -1))
        .with_ability(Ability::cycling("{B}"))
}
