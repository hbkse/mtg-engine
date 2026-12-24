use crate::helpers::*;
use crate::ids::TALONREND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Talonrend: Flying
// {U/R}: This creature gets +1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TALONREND, "Talonrend", "{4}{U}", &["Elemental"], 0, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{U/R}")],
                vec![],
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(-1),
                },
            )
            .with_text("{U/R}: This creature gets +1/-1 until end of turn."),
        )
}
