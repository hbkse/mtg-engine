use crate::helpers::*;
use crate::ids::NEZUMI_BONE_READER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Nezumi Bone-Reader: {B}, Sacrifice a creature: Target player discards a card. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEZUMI_BONE_READER,
        "Nezumi Bone-Reader",
        "{1}{B}",
        &["Rat", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![
                mana("{B}"),
                Cost::SacrificeMatching(creatures_you_control()),
            ],
            vec![TargetSpec::player()],
            discard_for(1, PlayerRef::Target(0)),
        )
        .with_text(
            "{B}, Sacrifice a creature: Target player discards a card. Activate only as a sorcery.",
        ),
    )
}
