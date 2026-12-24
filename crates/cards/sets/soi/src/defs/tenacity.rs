use crate::helpers::*;
use crate::ids::TENACITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Tenacity: Creatures you control get +1/+1 and gain lifelink until end of turn. Untap those creatures. (Damage dealt by those creatures also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(TENACITY, "Tenacity", "{3}{W}").spell(
        vec![],
        Effect::seq(vec![
            pump_team(1, 1),
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control()),
                Keyword::Lifelink,
            ),
            Effect::Untap(Objects::Matching(creatures_you_control())),
        ]),
    )
}
