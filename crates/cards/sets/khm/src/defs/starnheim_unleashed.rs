use crate::helpers::*;
use crate::ids::STARNHEIM_UNLEASHED;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Starnheim Unleashed: Create a 4/4 white Angel Warrior creature token with flying and vigilance. If this spell was foretold, create X of those tokens instead.
// Foretell {X}{X}{W} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    let angel = || token("khm", token_ids::ANGEL_WARRIOR_4_4_WHITE_FLYING_VIGILANCE);
    CardDefinition::sorcery(STARNHEIM_UNLEASHED, "Starnheim Unleashed", "{2}{W}{W}")
        .spell(
            vec![],
            // Rule 702.143c: whatever cost it was cast for.
            Effect::If {
                condition: Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::spell().with(Predicate::WasForetold),
                },
                then: Box::new(Effect::create_tokens_for(
                    PlayerRef::Controller,
                    angel(),
                    Amount::X,
                )),
                otherwise: Some(Box::new(Effect::create_tokens(angel(), 1))),
            },
        )
        .with_ability(Ability::foretell("{X}{X}{W}"))
}
