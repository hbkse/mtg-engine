use crate::ids::BUTCHERS_GLEE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Butcher's Glee: Target creature gets +3/+0 and gains lifelink until end of turn. Regenerate it. (Damage dealt by a creature with lifelink also causes its controller to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BUTCHERS_GLEE, "Butcher's Glee", "{2}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 3, 0),
            Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
            Effect::regenerate(Objects::Target(0)),
        ]),
    )
}
