use crate::ids::PRICE_OF_LOYALTY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Price of Loyalty: Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn. If mana from a Treasure was spent to cast this spell, that creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PRICE_OF_LOYALTY, "Price of Loyalty", "{2}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::Untap(Objects::Target(0)),
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::ManaFromSourcesSpentToCast(
                            ObjectFilter::permanent().subtype("Treasure"),
                        ),
                    },
                    n: 1,
                },
                Effect::pump(0, 2, 0),
            ),
        ]),
    )
}
