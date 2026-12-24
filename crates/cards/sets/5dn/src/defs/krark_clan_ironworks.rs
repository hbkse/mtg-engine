use crate::helpers::*;
use crate::ids::KRARK_CLAN_IRONWORKS;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::mana::ManaType;

// Krark-Clan Ironworks: Sacrifice an artifact: Add {C}{C}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(KRARK_CLAN_IRONWORKS, "Krark-Clan Ironworks", "{4}").with_ability(
        mana_ability(
            vec![Cost::SacrificeMatching(artifact().you_control())],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Colorless; 2])),
        )
        .with_text("Sacrifice an artifact: Add {C}{C}."),
    )
}
