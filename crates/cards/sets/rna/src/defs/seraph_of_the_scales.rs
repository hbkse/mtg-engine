use crate::helpers::*;
use crate::ids::SERAPH_OF_THE_SCALES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
// Seraph of the Scales: Flying
// {W}: This creature gains vigilance until end of turn.
// {B}: This creature gains deathtouch until end of turn.
// Afterlife 2 (When this creature dies, create two 1/1 white and black Spirit creature tokens with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERAPH_OF_THE_SCALES,
        "Seraph of the Scales",
        "{2}{W}{B}",
        &["Angel"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{W}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Vigilance),
        )
        .with_text("{W}: This creature gains vigilance until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Deathtouch),
        )
        .with_text("{B}: This creature gains deathtouch until end of turn."),
    )
    .with_ability(Ability::afterlife(2))
}
