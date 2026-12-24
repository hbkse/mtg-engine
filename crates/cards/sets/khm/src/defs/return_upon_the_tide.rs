use crate::helpers::*;
use crate::ids::RETURN_UPON_THE_TIDE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Return Upon the Tide: Return target creature card from your graveyard to the battlefield. If it's an Elf, create two 1/1 green Elf Warrior creature tokens.
// Foretell {3}{B} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RETURN_UPON_THE_TIDE, "Return Upon the Tide", "{4}{B}")
        .with_ability(Ability::foretell("{3}{B}"))
        .spell(
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                }
                .named("entered"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("entered"),
                        filter: ObjectFilter::permanent().subtype("Elf"),
                    },
                    Effect::create_tokens(token("khm", token_ids::ELF_WARRIOR_1_1_GREEN), 2),
                ),
            ]),
        )
}
