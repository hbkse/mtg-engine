use crate::ids::KINSBAILE_BALLOONIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kinsbaile Balloonist: Flying
// Whenever this creature attacks, you may have target creature gain flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KINSBAILE_BALLOONIST,
        "Kinsbaile Balloonist",
        "{3}{W}",
        &["Kithkin", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::gain_keyword(Objects::Target(0), Keyword::Flying)),
            },
        )
        .with_text("Whenever this creature attacks, you may have target creature gain flying until end of turn."),
    )
}
