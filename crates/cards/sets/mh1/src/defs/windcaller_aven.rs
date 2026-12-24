use crate::ids::WINDCALLER_AVEN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Windcaller Aven: Flying
// Cycling {U} ({U}, Discard this card: Draw a card.)
// When you cycle this card, target creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WINDCALLER_AVEN,
        "Windcaller Aven",
        "{4}{U}{U}",
        &["Bird", "Wizard"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::cycling("{U}"))
    .with_ability(
        Ability::triggered(
            Trigger::CycleThis,
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text("When you cycle this card, target creature gains flying until end of turn."),
    )
}
