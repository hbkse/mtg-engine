use crate::helpers::*;
use crate::ids::SHIELD_OF_THE_AGES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, PlayerRef};

// Shield of the Ages: {2}: Prevent the next 1 damage that would be dealt to you this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SHIELD_OF_THE_AGES, "Shield of the Ages", "{2}").with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![],
            Effect::prevent_next_damage_to_target(
                DamageTo::Players(PlayerRef::Controller),
                Amount::Fixed(1),
            ),
        )
        .with_text("{2}: Prevent the next 1 damage that would be dealt to you this turn."),
    )
}
