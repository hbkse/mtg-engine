use crate::ids::HIDDEN_RETREAT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{DamageShield, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hidden Retreat: Put a card from your hand on top of your library: Prevent all damage that would be dealt by target instant or sorcery spell this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HIDDEN_RETREAT, "Hidden Retreat", "{2}{W}").with_ability(
        Ability::activated(
            vec![Cost::put_on_top_of_library(
                ObjectFilter::card_in_hand().you_own(),
                1,
            )],
            vec![TargetSpec::object(
                ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]),
            )],
            DamageShield::dealt_by(Objects::Target(0)).effect(),
        )
        .with_text("Put a card from your hand on top of your library: Prevent all damage that would be dealt by target instant or sorcery spell this turn."),
    )
}
