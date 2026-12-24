use crate::helpers::*;
use crate::ids::NEPHALIA_MOONDRAKES;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Nephalia Moondrakes: Flying
// When this creature enters, target creature gains flying until end of turn.
// {4}{U}{U}, Exile this card from your graveyard: Creatures you control gain flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEPHALIA_MOONDRAKES,
        "Nephalia Moondrakes",
        "{5}{U}{U}",
        &["Drake"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text("When this creature enters, target creature gains flying until end of turn."),
    )
    .with_ability(graveyard_ability(
        vec![mana("{4}{U}{U}"), Cost::ExileThis],
        Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Flying),
        None,
        "{4}{U}{U}, Exile this card from your graveyard: Creatures you control gain flying until end of turn.",
    ))
}
