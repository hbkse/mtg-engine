use crate::helpers::*;
use crate::ids::FATHOM_FLEET_CAPTAIN;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fathom Fleet Captain: Menace
// Whenever this creature attacks, if you control another nontoken Pirate, you may pay {2}. If you do, create a 2/2 black Pirate creature token with menace.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FATHOM_FLEET_CAPTAIN,
        "Fathom Fleet Captain",
        "{1}{B}",
        &["Human", "Pirate"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            you_control_one(
                ObjectFilter::creature()
                    .subtype("Pirate")
                    .token(false)
                    .other()
                    .you_control(),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::create_tokens(
                    token("xln", token_ids::PIRATE_2_2_BLACK),
                    1,
                ))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks, if you control another nontoken Pirate, you may pay {2}. If you do, create a 2/2 black Pirate creature token with menace."),
    )
}
