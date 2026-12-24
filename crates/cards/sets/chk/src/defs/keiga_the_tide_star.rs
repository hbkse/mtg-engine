use crate::ids::KEIGA_THE_TIDE_STAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Keiga, the Tide Star: Flying
// When Keiga dies, gain control of target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEIGA_THE_TIDE_STAR,
        "Keiga, the Tide Star",
        "{5}{U}",
        &["Dragon", "Spirit"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::creature()],
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
        )
        .with_text("When Keiga dies, gain control of target creature."),
    )
}
