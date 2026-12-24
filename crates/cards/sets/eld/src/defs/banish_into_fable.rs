use crate::helpers::*;
use crate::ids::BANISH_INTO_FABLE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Banish into Fable: When you cast this spell from your hand, copy it if you control an artifact, then copy it if you control an enchantment. You may choose new targets for the copies.
// Return target nonland permanent to its owner's hand. You create a 2/2 white Knight creature token with vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BANISH_INTO_FABLE, "Banish into Fable", "{4}{W}{U}")
        .with_ability(
            Ability::triggered_if(
                Trigger::you_cast_this_spell(),
                Condition::CastFromHand,
                vec![],
                Effect::seq(vec![
                    Effect::when(
                        you_control_one(ObjectFilter::permanent().with_type(CardType::Artifact)),
                        Effect::copy_spell(Objects::Triggering),
                    ),
                    Effect::when(
                        you_control_one(ObjectFilter::permanent().with_type(CardType::Enchantment)),
                        Effect::copy_spell(Objects::Triggering),
                    ),
                ]),
            )
            .with_text("When you cast this spell from your hand, copy it if you control an artifact, then copy it if you control an enchantment. You may choose new targets for the copies."),
        )
        .spell(
            vec![TargetSpec::object(nonland_permanent())],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::create_tokens(token("eld", token_ids::KNIGHT_2_2_WHITE_VIGILANCE), 1),
            ]),
        )
}
