use crate::helpers::*;
use crate::ids::THE_EVERFORGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// The Everforger: Rulebreaker — A deck with this commander can have artifact creature and Equipment cards of any color identity and any basic land cards.
// Whenever you cast an artifact creature or Equipment spell, you may copy that spell. Do this only once each turn. (The copy becomes a token.)
// No game here has a commander (rule 903.3), so Rulebreaker does nothing.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_EVERFORGER, "The Everforger", "{6}", &["Construct"], 4, 5)
        .legendary()
        .also_type(CardType::Artifact)
        .with_ability(
            // Rule 603.2h: it doesn't trigger once a spell was copied this turn.
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().any_of(vec![
                    ObjectFilter::spell()
                        .with_type(CardType::Creature)
                        .with(Predicate::Type(vec![CardType::Artifact])),
                    ObjectFilter::spell().subtype("Equipment"),
                ])),
                vec![],
                // Rule 707.10f: the copy becomes a token as it resolves.
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::DoneOnceThisTurn,
                        Effect::copy_spell_same_targets(Objects::Triggering),
                    ])),
                },
            )
            .do_only_once_each_turn()
            .with_text("Whenever you cast an artifact creature or Equipment spell, you may copy that spell. Do this only once each turn."),
        )
}
