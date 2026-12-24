use crate::ids::WITHSTAND_DEATH;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Withstand Death: Target creature gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it. If its toughness is 0 or less, it still dies.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(WITHSTAND_DEATH, "Withstand Death", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
    )
}
