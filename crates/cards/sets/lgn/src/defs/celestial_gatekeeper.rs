use crate::helpers::*;
use crate::ids::CELESTIAL_GATEKEEPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Celestial Gatekeeper: Flying
// When this creature dies, exile it, then return up to two target Bird and/or Cleric permanent cards from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CELESTIAL_GATEKEEPER,
        "Celestial Gatekeeper",
        "{3}{W}{W}",
        &["Bird", "Cleric"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![
                TargetSpec::object(
                    permanent_card(FilterZone::Graveyard)
                        .you_own()
                        .subtype("Bird")
                        .subtype("Cleric"),
                )
                .up_to(Amount::Fixed(2)),
            ],
            Effect::seq(vec![
                Effect::exile(Objects::This),
                Effect::put_onto_battlefield(Objects::EachTarget),
            ]),
        )
        .with_text("When this creature dies, exile it, then return up to two target Bird and/or Cleric permanent cards from your graveyard to the battlefield."),
    )
}
