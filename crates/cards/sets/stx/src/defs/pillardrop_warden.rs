use crate::helpers::*;
use crate::ids::PILLARDROP_WARDEN;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Reach};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pillardrop Warden: Reach
// {2}, {T}, Sacrifice this creature: Return target instant or sorcery card from your graveyard to your hand. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PILLARDROP_WARDEN,
        "Pillardrop Warden",
        "{3}{R}",
        &["Spirit", "Dwarf"],
        1,
        5,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .any_type(&[CardType::Instant, CardType::Sorcery]),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{2}, {T}, Sacrifice this creature: Return target instant or sorcery card from your graveyard to your hand. Activate only as a sorcery."),
    )
}
