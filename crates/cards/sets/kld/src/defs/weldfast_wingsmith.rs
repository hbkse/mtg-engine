use crate::ids::WELDFAST_WINGSMITH;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Weldfast Wingsmith: Whenever an artifact you control enters, this creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WELDFAST_WINGSMITH,
        "Weldfast Wingsmith",
        "{3}{U}",
        &["Human", "Artificer"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            ),
            vec![],
            Effect::gain_keyword(Objects::This, Flying),
        )
        .with_text("Whenever an artifact you control enters, this creature gains flying until end of turn."),
    )
}
