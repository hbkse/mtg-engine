use crate::helpers::*;
use crate::ids::HACKROBAT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Hackrobat: Spectacle {B}{R} (You may cast this spell for its spectacle cost rather than its mana cost if an opponent lost life this turn.)
// {B}: This creature gains deathtouch until end of turn.
// {R}: This creature gets +2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HACKROBAT,
        "Hackrobat",
        "{1}{B}{R}",
        &["Human", "Rogue"],
        2,
        3,
    )
    .with_ability(Ability::spectacle("{B}{R}"))
    .with_ability(
        Ability::activated(
            vec![mana("{B}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Deathtouch),
        )
        .with_text("{B}: This creature gains deathtouch until end of turn."),
    )
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(2, -2))
            .with_text("{R}: This creature gets +2/-2 until end of turn."),
    )
}
