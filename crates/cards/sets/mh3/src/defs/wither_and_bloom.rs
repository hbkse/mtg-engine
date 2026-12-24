use crate::helpers::*;
use crate::ids::WITHER_AND_BLOOM;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wither and Bloom: Target creature gets -3/-3 until end of turn.
// {1}{B}, Exile this card from your graveyard: Put a +1/+1 counter on target creature you control. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WITHER_AND_BLOOM, "Wither and Bloom", "{1}{B}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -3, -3))
        .with_ability(renew(
            "{1}{B}",
            vec![TargetSpec::creature().you_control()],
            plus_one_counter_on(Objects::Target(0)),
            "{1}{B}, Exile this card from your graveyard: Put a +1/+1 counter on target creature you control. Activate only as a sorcery.",
        ))
}
