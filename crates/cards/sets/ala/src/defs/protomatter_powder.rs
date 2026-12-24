use crate::helpers::*;
use crate::ids::PROTOMATTER_POWDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Protomatter Powder: {4}{W}, {T}, Sacrifice this artifact: Return target artifact card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PROTOMATTER_POWDER, "Protomatter Powder", "{2}{U}").with_ability(
        Ability::activated(
            vec![mana("{4}{W}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Artifact)
                    .you_own(),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
        .with_text("{4}{W}, {T}, Sacrifice this artifact: Return target artifact card from your graveyard to the battlefield."),
    )
}
