use crate::helpers::*;
use crate::ids::PLAGUEBEARER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Plaguebearer: {X}{X}{B}: Destroy target nonblack creature with mana value X.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PLAGUEBEARER, "Plaguebearer", "{1}{B}", &["Zombie"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{X}{X}{B}")],
                vec![TargetSpec::object(
                    ObjectFilter::creature()
                        .not_color(Color::Black)
                        .mana_value_amount(Amount::X),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{X}{X}{B}: Destroy target nonblack creature with mana value X."),
        )
}
