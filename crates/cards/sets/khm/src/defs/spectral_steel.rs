use crate::helpers::*;
use crate::ids::SPECTRAL_STEEL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spectral Steel: Enchant creature
// Enchanted creature gets +2/+2.
// {1}{W}, Exile this card from your graveyard: Return another target Aura or Equipment card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SPECTRAL_STEEL,
        "Spectral Steel",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(
        from_graveyard(
            vec![mana("{1}{W}"), Cost::ExileThis],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .any_of(vec![
                        ObjectFilter::card_in_graveyard().subtype("Aura"),
                        ObjectFilter::card_in_graveyard().subtype("Equipment"),
                    ])
                    .other(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
            false,
        )
        .with_text("{1}{W}, Exile this card from your graveyard: Return another target Aura or Equipment card from your graveyard to your hand."),
    )
}
