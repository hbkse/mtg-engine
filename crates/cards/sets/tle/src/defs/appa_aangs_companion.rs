use crate::ids::APPA_AANGS_COMPANION;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Appa, Aang's Companion: Flying (This creature can't be blocked except by creatures with flying or reach.)
// Whenever Appa attacks, another target attacking creature without flying gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        APPA_AANGS_COMPANION,
        "Appa, Aang's Companion",
        "{3}{W}",
        &["Bison", "Ally"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .attacking()
                    .without_keyword(Keyword::Flying)
                    .other(),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text("Whenever Appa attacks, another target attacking creature without flying gains flying until end of turn."),
    )
}
