use crate::helpers::*;
use crate::ids::PATCH_UP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{TargetSpec, Together};

// Patch Up: Return up to three target creature cards with total mana value 3 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PATCH_UP, "Patch Up", "{2}{W}").spell(
        vec![
            TargetSpec::object(creature_card_in_your_graveyard())
                .up_to(Amount::Fixed(3))
                .together(Together::TotalManaValueAtMost(Amount::Fixed(3))),
        ],
        Effect::PutOntoBattlefield {
            what: Objects::EachTarget,
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
    )
}
