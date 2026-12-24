use crate::helpers::*;
use crate::ids::BIOTECH_SPECIALIST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Biotech Specialist: When this creature enters, create a Lander token. (It's an artifact with "{2}, {T}, Sacrifice this token: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.")
// Whenever you sacrifice an artifact, this creature deals 2 damage to target opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BIOTECH_SPECIALIST,
        "Biotech Specialist",
        "{R}{G}",
        &["Insect", "Scientist"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens(token("eoe", token_ids::LANDER), 1),
        )
        .with_text("When this creature enters, create a Lander token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            ),
            vec![TargetSpec::opponent()],
            Effect::damage(2, 0),
        )
        .with_text(
            "Whenever you sacrifice an artifact, this creature deals 2 damage to target opponent.",
        ),
    )
}
