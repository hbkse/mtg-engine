use crate::ids::PHYREXIAN_PEGASUS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Phyrexian Pegasus: Flying
// Whenever this creature attacks, another target attacking creature without flying gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_PEGASUS,
        "Phyrexian Pegasus",
        "{2}{W}",
        &["Phyrexian", "Pegasus"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .attacking()
                    .without_keyword(Keyword::Flying)
                    .other(),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text("Whenever this creature attacks, another target attacking creature without flying gains flying until end of turn."),
    )
}
