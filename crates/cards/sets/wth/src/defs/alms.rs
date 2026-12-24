use crate::helpers::*;
use crate::ids::ALMS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Alms: {1}, Exile the top card of your graveyard: Prevent the next 1 damage that would be dealt to target creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ALMS, "Alms", "{W}").with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::ExileMatching(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .top_of_graveyard_among(ObjectFilter::card_in_graveyard()),
                ),
            ],
            vec![TargetSpec::creature()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(1)),
        )
        .with_text("{1}, Exile the top card of your graveyard: Prevent the next 1 damage that would be dealt to target creature this turn."),
    )
}
