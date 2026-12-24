use crate::ids::UNDERGROWTH_RECON;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Undergrowth Recon: At the beginning of your upkeep, return target land card from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(UNDERGROWTH_RECON, "Undergrowth Recon", "{1}{G}{G}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Land),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                tapped: true,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        )
        .with_text("At the beginning of your upkeep, return target land card from your graveyard to the battlefield tapped."),
    )
}
