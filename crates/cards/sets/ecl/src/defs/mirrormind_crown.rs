use crate::helpers::*;
use crate::ids::MIRRORMIND_CROWN;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mirrormind Crown: As long as this Equipment is attached to a creature, the first time you would create one or more tokens each turn, you may instead create that many tokens that are copies of equipped creature.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(MIRRORMIND_CROWN, "Mirrormind Crown", "{4}", "{2}")
        // Rules 614.1a / 707.2: an optional replacement, asked as the
        // tokens would be created.
        .with_ability(Ability::as_long_as(
            Condition::All(vec![
                Condition::Matches {
                    what: Objects::Attached,
                    filter: ObjectFilter::creature(),
                },
                first_token_creation_this_turn(),
            ]),
            StaticAbility::Replace {
                event: ProposedEvent::TokensCreated {
                    by: Who::Any,
                    what: Some(ObjectFilter::permanent().you_own()),
                },
                instead: Instead::Optional(Box::new(Instead::CreateTokenCopies(Objects::Attached))),
            },
        ))
}
