use crate::helpers::*;
use crate::ids::CONSERVATOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, PlayerRef};

// Conservator: {3}, {T}: Prevent the next 2 damage that would be dealt to you this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CONSERVATOR, "Conservator", "{4}").with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![],
            // Rule 615.7: a shield preventing the next 2 damage.
            DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                .next(Amount::Fixed(2))
                .effect(),
        )
        .with_text("{3}, {T}: Prevent the next 2 damage that would be dealt to you this turn."),
    )
}
