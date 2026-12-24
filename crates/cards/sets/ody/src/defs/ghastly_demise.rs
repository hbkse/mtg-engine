use crate::helpers::*;
use crate::ids::GHASTLY_DEMISE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ghastly Demise: Destroy target nonblack creature if its toughness is less than or equal to the number of cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GHASTLY_DEMISE, "Ghastly Demise", "{B}")
        // Counted as it resolves, the spell itself not yet in the graveyard.
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().not_color(Color::Black),
            )],
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature()
                        .max_toughness_amount(count(ObjectFilter::card_in_graveyard().you_own())),
                },
                Effect::Destroy(Objects::Target(0)),
            ),
        )
}
