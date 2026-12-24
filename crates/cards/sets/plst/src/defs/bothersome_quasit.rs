use crate::helpers::*;
use crate::ids::BOTHERSOME_QUASIT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bothersome Quasit: Menace
// Goaded creatures your opponents control can't block.
// Whenever you cast a noncreature spell, goad target creature an opponent controls. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOTHERSOME_QUASIT,
        "Bothersome Quasit",
        "{2}{R}",
        &["Demon"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: opponents_creatures().goaded(true),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![TargetSpec::object(opponents_creature())],
            Effect::goad(Objects::Target(0)),
        )
        .with_text(
            "Whenever you cast a noncreature spell, goad target creature an opponent controls.",
        ),
    )
}
