use crate::helpers::*;
use crate::ids::DRANA_KALASTRIA_BLOODCHIEF;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Drana, Kalastria Bloodchief: Flying
// {X}{B}{B}: Target creature gets -0/-X until end of turn and Drana gets +X/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRANA_KALASTRIA_BLOODCHIEF,
        "Drana, Kalastria Bloodchief",
        "{3}{B}{B}",
        &["Vampire", "Shaman"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{X}{B}{B}")],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Target(0),
                    power: Amount::Fixed(0),
                    toughness: Amount::Scaled(Box::new(Amount::X), -1),
                },
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::X,
                    toughness: Amount::Fixed(0),
                },
            ]),
        )
        .with_text("{X}{B}{B}: Target creature gets -0/-X until end of turn and Drana gets +X/+0 until end of turn."),
    )
}
