use crate::helpers::*;
use crate::ids::INGENIOUS_MASTERY;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Ingenious Mastery: You may pay {2}{U} rather than pay this spell's mana cost.
// If the {2}{U} cost was paid, you draw three cards, then an opponent creates two Treasure tokens and they scry 2. If that cost wasn't paid, you draw X cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INGENIOUS_MASTERY, "Ingenious Mastery", "{X}{2}{U}")
        .with_ability(Ability::alternative_cost(cost("{2}{U}")))
        .spell(
            vec![],
            Effect::if_else(
                Condition::AlternativeCostPaid(AlternativeCost::Printed),
                Effect::seq(vec![
                    Effect::draw(3),
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachOpponent,
                        effect: Box::new(Effect::seq(vec![
                            Effect::create_tokens_for(
                                PlayerRef::ThatPlayer,
                                token("stx", token_ids::TREASURE),
                                Amount::Fixed(2),
                            ),
                            Effect::scry(2),
                        ])),
                    },
                ]),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::X,
                },
            ),
        )
}
