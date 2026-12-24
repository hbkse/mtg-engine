use crate::helpers::*;
use crate::ids::MOONGLOVE_CHANGELING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Moonglove Changeling: Changeling (This card is every creature type.)
// {B}: This creature gains deathtouch until end of turn. (Any amount of damage it deals to a creature is enough to destroy that creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOONGLOVE_CHANGELING,
        "Moonglove Changeling",
        "{2}{B}",
        &["Shapeshifter"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Changeling])
    .with_ability(
        Ability::activated(
            vec![mana("{B}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Deathtouch),
        )
        .with_text("{B}: This creature gains deathtouch until end of turn. (Any amount of damage it deals to a creature is enough to destroy that creature.)"),
    )
}
