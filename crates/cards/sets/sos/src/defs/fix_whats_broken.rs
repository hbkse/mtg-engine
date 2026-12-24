use crate::ids::FIX_WHATS_BROKEN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Fix What's Broken: As an additional cost to cast this spell, pay X life.
// Return each artifact and creature card with mana value X from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FIX_WHATS_BROKEN, "Fix What's Broken", "{2}{W}{B}")
        .with_ability(Ability::AdditionalCost(Cost::PayXLife))
        .spell(
            vec![],
            Effect::PutOntoBattlefield {
                what: Objects::Matching(
                    ObjectFilter::card_in_graveyard()
                        .any_type(&[Artifact, Creature])
                        .you_control()
                        .mana_value_amount(Amount::X),
                ),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
}
