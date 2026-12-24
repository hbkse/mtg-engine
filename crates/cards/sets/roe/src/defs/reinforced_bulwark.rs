use crate::ids::REINFORCED_BULWARK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Reinforced Bulwark: Defender
// {T}: Prevent the next 1 damage that would be dealt to you this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REINFORCED_BULWARK,
        "Reinforced Bulwark",
        "{3}",
        &["Wall"],
        0,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                .next(Amount::Fixed(1))
                .effect(),
        )
        .with_text("{T}: Prevent the next 1 damage that would be dealt to you this turn."),
    )
}
