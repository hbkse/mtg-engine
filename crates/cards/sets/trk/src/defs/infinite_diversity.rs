use crate::helpers::*;
use crate::ids::INFINITE_DIVERSITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Infinite Diversity: Federation — Exile target instant or sorcery card from your graveyard. Copy that card X times, where X is the number of creature types among non-Borg creatures you control. You may cast the copies without paying their mana costs. Exile Infinite Diversity.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INFINITE_DIVERSITY, "Infinite Diversity", "{7}{R}{R}").spell(
        vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            // Rules 707.12 / 608.2g: each copy may be cast as this resolves.
            Effect::Repeat {
                times: Amount::Aggregate {
                    over: Objects::Matching(creatures_you_control().not_subtype("Borg")),
                    what: Aggregate::DistinctSubtypes(mtg_engine_core::card::CardType::Creature),
                },
                effect: Box::new(Effect::cast_copy_of(Objects::Target(0), true)),
            },
            Effect::exile(Objects::This),
        ]),
    )
}
