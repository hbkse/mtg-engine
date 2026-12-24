use crate::helpers::*;
use crate::ids::HERALD_OF_ANGUISH;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Herald of Anguish: Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done activating mana abilities pays for {1}.)
// Flying
// At the beginning of your end step, each opponent discards a card.
// {1}{B}, Sacrifice an artifact: Target creature gets -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERALD_OF_ANGUISH,
        "Herald of Anguish",
        "{5}{B}{B}",
        &["Demon"],
        5,
        5,
    )
    .with_ability(Ability::improvise())
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            discard_for(1, PlayerRef::EachOpponent),
        )
        .with_text("At the beginning of your end step, each opponent discards a card."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{B}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Artifact)),
            ],
            vec![TargetSpec::creature()],
            Effect::pump(0, -2, -2),
        )
        .with_text("{1}{B}, Sacrifice an artifact: Target creature gets -2/-2 until end of turn."),
    )
}
