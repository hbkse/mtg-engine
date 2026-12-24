use crate::helpers::*;
use crate::ids::MAVREN_FEIN_DUSK_APOSTLE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mavren Fein, Dusk Apostle: Whenever one or more nontoken Vampires you control attack, create a 1/1 white Vampire creature token with lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAVREN_FEIN_DUSK_APOSTLE,
        "Mavren Fein, Dusk Apostle",
        "{2}{W}",
        &["Vampire", "Cleric"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::attack_with(
                Who::You,
                ObjectFilter::creature().subtype("Vampire").token(false),
                1,
            ),
            vec![],
            Effect::create_tokens(token("xln", token_ids::VAMPIRE_1_1_WHITE), 1),
        )
        .with_text("Whenever one or more nontoken Vampires you control attack, create a 1/1 white Vampire creature token with lifelink."),
    )
}
