use crate::ids::FEROCIOUS_CHARGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Ferocious Charge: Target creature gets +4/+4 until end of turn. Scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FEROCIOUS_CHARGE, "Ferocious Charge", "{2}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::pump(0, 4, 4), Effect::scry(2)]),
    )
}
