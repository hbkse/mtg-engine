use crate::helpers::*;
use crate::ids::JODAHS_AVENGER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Jodah's Avenger: {0}: Until end of turn, this creature gets -1/-1 and gains your choice of double strike, protection from red, vigilance, or shadow. (A creature with shadow can block or be blocked by only creatures with shadow.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JODAHS_AVENGER,
        "Jodah's Avenger",
        "{5}{U}",
        &["Shapeshifter"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{0}")],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(-1, -1),
                Effect::ChoiceOf(vec![
                    Effect::gain_keyword(Objects::This, Keyword::DoubleStrike),
                    Effect::gain_ability(
                        Objects::This,
                        Ability::ProtectionFrom(
                            ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
                        ),
                    ),
                    Effect::gain_keyword(Objects::This, Keyword::Vigilance),
                    Effect::gain_keyword(Objects::This, Keyword::Shadow),
                ]),
            ]),
        )
        .with_text("{0}: Until end of turn, this creature gets -1/-1 and gains your choice of double strike, protection from red, vigilance, or shadow. (A creature with shadow can block or be blocked by only creatures with shadow.)"),
    )
}
