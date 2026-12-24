use crate::helpers::*;
use crate::ids::TRUEFIRE_PALADIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Truefire Paladin: Vigilance
// {R}{W}: This creature gets +2/+0 until end of turn.
// {R}{W}: This creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRUEFIRE_PALADIN,
        "Truefire Paladin",
        "{R}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::activated(vec![mana("{R}{W}")], vec![], Effect::pump_self(2, 0))
            .with_text("{R}{W}: This creature gets +2/+0 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}{W}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
        )
        .with_text("{R}{W}: This creature gains first strike until end of turn."),
    )
}
