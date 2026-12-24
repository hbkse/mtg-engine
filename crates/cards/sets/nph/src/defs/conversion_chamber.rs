use crate::helpers::*;
use crate::ids::CONVERSION_CHAMBER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Conversion Chamber: {2}, {T}: Exile target artifact card from a graveyard. Put a charge counter on this artifact.
// {2}, {T}, Remove a charge counter from this artifact: Create a 3/3 colorless Phyrexian Golem artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CONVERSION_CHAMBER, "Conversion Chamber", "{3}")
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().with_type(CardType::Artifact),
                )],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)),
                    put_counters(Objects::This, named("charge"), 1),
                ]),
            )
            .with_text("{2}, {T}: Exile target artifact card from a graveyard. Put a charge counter on this artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: named("charge"),
                        count: 1,
                    },
                ],
                vec![],
                Effect::create_tokens(token("nph", token_ids::PHYREXIAN_GOLEM), 1),
            )
            .with_text("{2}, {T}, Remove a charge counter from this artifact: Create a 3/3 colorless Phyrexian Golem artifact creature token."),
        )
}
