use crate::helpers::*;
use crate::ids::SKY_CRIER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Sky Crier: Flying, lifelink
// {3}{W}: You and target opponent each draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKY_CRIER, "Sky Crier", "{1}{W}", &["Bird", "Citizen"], 1, 1)
        .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
        .with_ability(
            Ability::activated(
                vec![mana("{3}{W}")],
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::DrawCards {
                        player: PlayerRef::Target(0),
                        count: Amount::Fixed(1),
                    },
                ]),
            )
            .with_text("{3}{W}: You and target opponent each draw a card."),
        )
}
