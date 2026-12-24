use crate::helpers::*;
use crate::ids::DOWSING_SHAMAN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dowsing Shaman: {2}{G}, {T}: Return target enchantment card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOWSING_SHAMAN,
        "Dowsing Shaman",
        "{4}{G}",
        &["Centaur", "Shaman"],
        3,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Enchantment),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{2}{G}, {T}: Return target enchantment card from your graveyard to your hand."),
    )
}
