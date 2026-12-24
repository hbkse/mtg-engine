use crate::helpers::*;
use crate::ids::SOUL_OF_THEROS;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Soul of Theros: Vigilance
// {4}{W}{W}: Creatures you control get +2/+2 and gain first strike and lifelink until end of turn.
// {4}{W}{W}, Exile this card from your graveyard: Creatures you control get +2/+2 and gain first strike and lifelink until end of turn.
pub fn card() -> CardDefinition {
    // Rule 611.2c: only the creatures you control as it resolves.
    let rally = || {
        Effect::seq(vec![
            pump_team(2, 2),
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), FirstStrike),
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Lifelink),
        ])
    };
    CardDefinition::creature(
        SOUL_OF_THEROS,
        "Soul of Theros",
        "{4}{W}{W}",
        &["Avatar"],
        6,
        6,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::activated(vec![mana("{4}{W}{W}")], vec![], rally()).with_text(
            "{4}{W}{W}: Creatures you control get +2/+2 and gain first strike and lifelink until end of turn.",
        ),
    )
    .with_ability(graveyard_ability(
        vec![mana("{4}{W}{W}"), Cost::ExileThis],
        rally(),
        None,
        "{4}{W}{W}, Exile this card from your graveyard: Creatures you control get +2/+2 and gain first strike and lifelink until end of turn.",
    ))
}
