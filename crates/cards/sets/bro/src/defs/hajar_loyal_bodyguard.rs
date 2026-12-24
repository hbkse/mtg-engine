use crate::helpers::*;
use crate::ids::HAJAR_LOYAL_BODYGUARD;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Hajar, Loyal Bodyguard: Sacrifice Hajar: Legendary creatures you control get +1/+0 and gain indestructible until end of turn.
pub fn card() -> CardDefinition {
    let legendary = || creatures_you_control().supertype(Supertype::Legendary);
    CardDefinition::creature(
        HAJAR_LOYAL_BODYGUARD,
        "Hajar, Loyal Bodyguard",
        "{R}{G}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            Effect::seq(vec![
                pump_all(legendary(), Amount::Fixed(1)),
                Effect::gain_keyword(Objects::Matching(legendary()), Keyword::Indestructible),
            ]),
        )
        .with_text("Sacrifice Hajar: Legendary creatures you control get +1/+0 and gain indestructible until end of turn."),
    )
}
