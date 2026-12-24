use crate::ids::BONE_CAIRN_BUTCHER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Bone-Cairn Butcher: Mobilize 2 (Whenever this creature attacks, create two tapped and attacking 1/1 red Warrior creature tokens. Sacrifice them at the beginning of the next end step.)
// Attacking tokens you control have deathtouch.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BONE_CAIRN_BUTCHER,
        "Bone-Cairn Butcher",
        "{1}{R}{W}{B}",
        &["Demon"],
        4,
        4,
    )
    .with_ability(Ability::mobilize(2))
    .with_ability(Ability::grant(
        ObjectFilter::creature()
            .you_control()
            .token(true)
            .attacking(),
        Keyword::Deathtouch,
    ))
}
