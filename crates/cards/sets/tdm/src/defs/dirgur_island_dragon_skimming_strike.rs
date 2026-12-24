use crate::ids::DIRGUR_ISLAND_DRAGON_SKIMMING_STRIKE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Dirgur Island Dragon: Flying
// Ward {2}
// // Skimming Strike: Tap up to one target creature. Draw a card. (Then shuffle this card into its owner's library.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIRGUR_ISLAND_DRAGON_SKIMMING_STRIKE,
        "Dirgur Island Dragon",
        "{5}{U}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::ward("{2}", 0))
    .with_omen(
        CardDefinition::instant(
            DIRGUR_ISLAND_DRAGON_SKIMMING_STRIKE,
            "Skimming Strike",
            "{1}{U}",
        )
        .with_subtypes(&["Omen"])
        .spell(
            vec![TargetSpec::creature().optional()],
            Effect::seq(vec![Effect::Tap(Objects::Target(0)), Effect::draw(1)]),
        ),
    )
}
