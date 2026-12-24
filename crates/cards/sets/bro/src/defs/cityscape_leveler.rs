use crate::helpers::*;
use crate::ids::CITYSCAPE_LEVELER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cityscape Leveler: Trample
// When you cast this spell and whenever this creature attacks, destroy up to one target nonland permanent. Its controller creates a tapped Powerstone token.
// Unearth {8}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CITYSCAPE_LEVELER,
        "Cityscape Leveler",
        "{8}",
        &["Construct"],
        8,
        8,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Trample])
    .with_ability(
        // Rule 113.6k: the cast part works on the stack.
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::you_cast_this_spell(), Trigger::this_attacks()]),
            vec![TargetSpec::object(
                ObjectFilter::permanent().not_type(CardType::Land),
            )
            .optional()],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                // "Its controller": as it last existed if it was destroyed.
                Effect::create_tokens_for(
                    PlayerRef::ControllerOfTarget(0),
                    token("bro", token_ids::POWERSTONE),
                    Amount::Fixed(1),
                )
                .tapped(),
            ]),
        )
        .with_text("When you cast this spell and whenever this creature attacks, destroy up to one target nonland permanent. Its controller creates a tapped Powerstone token."),
    )
    .with_ability(Ability::unearth("{8}"))
}
