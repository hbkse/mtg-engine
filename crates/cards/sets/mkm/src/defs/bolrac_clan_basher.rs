use crate::ids::BOLRAC_CLAN_BASHER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Bolrac-Clan Basher: Double strike, trample
// Disguise {3}{R}{R} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOLRAC_CLAN_BASHER,
        "Bolrac-Clan Basher",
        "{4}{R}{R}",
        &["Cyclops", "Warrior"],
        3,
        2,
    )
    .with_keywords(&[DoubleStrike, Trample])
    .with_ability(Ability::disguise("{3}{R}{R}"))
}
