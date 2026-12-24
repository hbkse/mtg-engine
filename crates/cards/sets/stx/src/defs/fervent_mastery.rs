use crate::helpers::*;
use crate::ids::FERVENT_MASTERY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Fervent Mastery: You may pay {2}{R}{R} rather than pay this spell's mana cost.
// If the {2}{R}{R} cost was paid, an opponent discards any number of cards, then draws that many cards.
// Search your library for up to three cards, put them into your hand, shuffle, then discard three cards at random.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FERVENT_MASTERY, "Fervent Mastery", "{3}{R}{R}")
        .with_ability(Ability::alternative_cost(cost("{2}{R}{R}")))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::when(
                    Condition::AlternativeCostPaid(AlternativeCost::Printed),
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachOpponent,
                        effect: Box::new(Effect::seq(vec![
                            Effect::DiscardAnyNumber {
                                player: PlayerRef::ThatPlayer,
                                max: None,
                            }
                            .named("discarded"),
                            Effect::DrawCards {
                                player: PlayerRef::ThatPlayer,
                                count: Amount::named("discarded"),
                            },
                        ])),
                    },
                ),
                // "Up to three cards": it may find fewer (no stated
                // quality, rule 701.23d).
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Library,
                    filter: ObjectFilter::card_in_library(),
                    min: 0,
                    max: 3,
                    destination: CardDestination::Hand,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                },
                Effect::DiscardAtRandom {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                },
            ]),
        )
}
