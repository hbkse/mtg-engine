use crate::ids::KITESAIL_SKIRMISHER;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kitesail Skirmisher: Flying
// Whenever this creature attacks, another target creature attacking the same player or planeswalker gains flying until end of turn.
// Encore {4}{U} ({4}{U}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KITESAIL_SKIRMISHER,
        "Kitesail Skirmisher",
        "{3}{U}",
        &["Human", "Pirate"],
        3,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .other()
                    .attacking_what_source_attacks(),
            )],
            Effect::gain_keyword(Objects::Target(0), Flying),
        )
        .with_text("Whenever this creature attacks, another target creature attacking the same player or planeswalker gains flying until end of turn."),
    )
    .with_ability(Ability::encore("{4}{U}"))
}
