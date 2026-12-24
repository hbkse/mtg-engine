use crate::helpers::*;
use crate::ids::WALL_OF_TANGLECORD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Wall of Tanglecord: Defender
// {G}: This creature gains reach until end of turn. (It can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALL_OF_TANGLECORD,
        "Wall of Tanglecord",
        "{2}",
        &["Wall"],
        0,
        6,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(
            vec![mana("{G}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Reach),
        )
        .with_text("{G}: This creature gains reach until end of turn. (It can block creatures with flying.)"),
    )
}
