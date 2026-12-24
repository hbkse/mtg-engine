use crate::helpers::*;
use crate::ids::TEFERIS_HONOR_GUARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Teferi's Honor Guard: Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)
// {U}{U}: This creature phases out. (While it's phased out, it's treated as though it doesn't exist. It phases in before you untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEFERIS_HONOR_GUARD,
        "Teferi's Honor Guard",
        "{2}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::flanking())
    .with_ability(
        Ability::activated(
            vec![mana("{U}{U}")],
            vec![],
            Effect::phase_out(Objects::This),
        )
        .with_text("{U}{U}: This creature phases out."),
    )
}
