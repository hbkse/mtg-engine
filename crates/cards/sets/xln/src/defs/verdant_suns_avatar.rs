use crate::helpers::*;
use crate::ids::VERDANT_SUNS_AVATAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Verdant Sun's Avatar: Whenever this creature or another creature you control enters, you gain life equal to that creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VERDANT_SUNS_AVATAR,
        "Verdant Sun's Avatar",
        "{5}{G}{G}",
        &["Dinosaur", "Avatar"],
        5,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(this_or(creatures_you_control())),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Toughness,
                },
            },
        )
        .with_text("Whenever this creature or another creature you control enters, you gain life equal to that creature's toughness."),
    )
}
