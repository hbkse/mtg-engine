use crate::ids::KRARK_CLAN_SHAMAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::Artifact;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Krark-Clan Shaman: Sacrifice an artifact: This creature deals 1 damage to each creature without flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRARK_CLAN_SHAMAN,
        "Krark-Clan Shaman",
        "{R}",
        &["Goblin", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().with_type(Artifact),
            )],
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().without_keyword(Keyword::Flying)),
                amount: Amount::Fixed(1),
            },
        )
        .with_text(
            "Sacrifice an artifact: This creature deals 1 damage to each creature without flying.",
        ),
    )
}
