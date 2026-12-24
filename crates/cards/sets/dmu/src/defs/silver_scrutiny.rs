use crate::ids::SILVER_SCRUTINY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Silver Scrutiny: You may cast this spell as though it had flash if X is 3 or less. Draw X cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SILVER_SCRUTINY, "Silver Scrutiny", "{X}{U}{U}")
        // Rule 601.3d.
        .with_ability(Ability::FlashIf(Condition::Not(Box::new(
            Condition::AmountAtLeast {
                amount: Amount::X,
                n: 4,
            },
        ))))
        .spell(
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::X,
            },
        )
}
