use crate::ids::ELDER_DEEP_FIEND;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::TargetSpec;

// Elder Deep-Fiend: Flash
// Emerge {5}{U}{U} (You may cast this spell by sacrificing a creature and paying the emerge cost reduced by that creature's mana value.)
// When you cast this spell, tap up to four target permanents.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELDER_DEEP_FIEND,
        "Elder Deep-Fiend",
        "{8}",
        &["Eldrazi", "Octopus"],
        5,
        6,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::emerge("{5}{U}{U}"))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![TargetSpec::permanent().up_to(Amount::Fixed(4))],
            Effect::Tap(Objects::EachTarget),
        )
        .with_text("When you cast this spell, tap up to four target permanents."),
    )
}
