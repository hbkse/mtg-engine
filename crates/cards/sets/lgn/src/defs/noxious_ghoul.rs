use crate::helpers::*;
use crate::ids::NOXIOUS_GHOUL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Noxious Ghoul: Whenever this creature or another Zombie enters, all non-Zombie creatures get -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOXIOUS_GHOUL,
        "Noxious Ghoul",
        "{3}{B}{B}",
        &["Zombie"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .any_of(vec![ObjectFilter::attached_self(), of_type("Zombie")]),
            ),
            vec![],
            Effect::pump(
                Objects::Matching(ObjectFilter::creature().not_subtype("Zombie")),
                -1,
                -1,
            ),
        )
        .with_text("Whenever this creature or another Zombie enters, all non-Zombie creatures get -1/-1 until end of turn."),
    )
}
