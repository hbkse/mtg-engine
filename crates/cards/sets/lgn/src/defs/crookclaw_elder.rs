use crate::helpers::*;
use crate::ids::CROOKCLAW_ELDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Crookclaw Elder: Flying
// Tap two untapped Birds you control: Draw a card.
// Tap two untapped Wizards you control: Target creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CROOKCLAW_ELDER,
        "Crookclaw Elder",
        "{5}{U}",
        &["Bird", "Wizard"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(of_type("Bird").you_control(), 2)],
            vec![],
            Effect::draw(1),
        )
        .with_text("Tap two untapped Birds you control: Draw a card."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(of_type("Wizard").you_control(), 2)],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text(
            "Tap two untapped Wizards you control: Target creature gains flying until end of turn.",
        ),
    )
}
