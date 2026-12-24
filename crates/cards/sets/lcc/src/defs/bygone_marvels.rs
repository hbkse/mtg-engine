use crate::helpers::*;
use crate::ids::BYGONE_MARVELS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Bygone Marvels: Descend 8 — When you cast this spell, if there are eight or more permanent cards in your graveyard, copy this spell twice. You may choose new targets for the copies.
// Return target permanent card from your graveyard to your hand. Exile Bygone Marvels.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BYGONE_MARVELS, "Bygone Marvels", "{G}{G}")
        .with_ability(
            Ability::triggered_if(
                Trigger::you_cast_this_spell(),
                Condition::AmountAtLeast {
                    amount: count(permanent_card(FilterZone::Graveyard).you_control()),
                    n: 8,
                },
                vec![],
                Effect::copy_spells(Objects::Triggering).times(2),
            )
            .with_text("Descend 8 — When you cast this spell, if there are eight or more permanent cards in your graveyard, copy this spell twice. You may choose new targets for the copies."),
        )
        .spell(
            vec![TargetSpec::object(
                permanent_card(FilterZone::Graveyard).you_own(),
            )],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                // Rule 608.2n: exiled as it finishes resolving.
                Effect::exile(Objects::This),
            ]),
        )
}
