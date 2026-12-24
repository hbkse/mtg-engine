use crate::helpers::*;
use crate::ids::KRARK_CLAN_STOKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::mana::ManaType::Red;

// Krark-Clan Stoker: {T}, Sacrifice an artifact: Add {R}{R}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRARK_CLAN_STOKER,
        "Krark-Clan Stoker",
        "{2}{R}",
        &["Goblin", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeMatching(artifact())],
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![Red, Red])),
        )
        .with_text("{T}, Sacrifice an artifact: Add {R}{R}."),
    )
}
