use crate::helpers::*;
use crate::ids::SCORNFUL_AETHER_LICH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Scornful Aether-Lich: {W}{B}: This creature gains fear and vigilance until end of turn. (Attacking doesn't cause it to tap, and it can't be blocked except by artifact creatures and/or black creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCORNFUL_AETHER_LICH,
        "Scornful Aether-Lich",
        "{3}{U}",
        &["Zombie", "Wizard"],
        2,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{W}{B}")],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Keyword::Fear),
                Effect::gain_keyword(Objects::This, Keyword::Vigilance),
            ]),
        )
        .with_text("{W}{B}: This creature gains fear and vigilance until end of turn. (Attacking doesn't cause it to tap, and it can't be blocked except by artifact creatures and/or black creatures.)"),
    )
}
