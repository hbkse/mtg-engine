use crate::ids::SHATTERED_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Shattered Angel: Flying
// Whenever a land an opponent controls enters, you may gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHATTERED_ANGEL,
        "Shattered Angel",
        "{3}{W}{W}",
        &["Phyrexian", "Angel"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .opponent_controls(),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_life(3)),
            },
        )
        .with_text("Whenever a land an opponent controls enters, you may gain 3 life."),
    )
}
