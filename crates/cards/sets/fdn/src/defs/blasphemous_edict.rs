use crate::helpers::*;
use crate::ids::BLASPHEMOUS_EDICT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Blasphemous Edict: You may pay {B} rather than pay this spell's mana cost if there are thirteen or more creatures on the battlefield. Each player sacrifices thirteen creatures of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BLASPHEMOUS_EDICT, "Blasphemous Edict", "{3}{B}{B}")
        .with_ability(Ability::AlternativeCost {
            cost: cost("{B}"),
            condition: Some(Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::creature()),
                    what: Aggregate::Count,
                },
                n: 13,
            }),
            additional: vec![],
            spend_only_mana_from: None,
        })
        .spell(
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::EachPlayer,
                filter: ObjectFilter::creature(),
                count: mtg_engine_core::effect::Amount::Fixed(13),
            },
        )
}
