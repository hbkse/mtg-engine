use crate::helpers::*;
use crate::ids::GOLLUMS_BITE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Gollum's Bite: Target creature gets -2/-2 until end of turn.
// {3}{B}, Exile this card from your graveyard: The Ring tempts you. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GOLLUMS_BITE, "Gollum's Bite", "{B}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -2, -2))
        .with_ability(renew(
            "{3}{B}",
            vec![],
            Effect::ring_tempts_you(),
            "{3}{B}, Exile this card from your graveyard: The Ring tempts you. Activate only as a sorcery.",
        ))
}
