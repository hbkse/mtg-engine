use crate::ids::NISSAS_REVELATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Nissa's Revelation: Scry 5, then reveal the top card of your library. If it's a creature card, you draw cards equal to its power and you gain life equal to its toughness.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::sorcery(NISSAS_REVELATION, "Nissa's Revelation", "{5}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::scry(5),
            Effect::Reveal(top()),
            Effect::when(
                Condition::Matches {
                    what: top(),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                },
                // Both amounts are the revealed card's, read while it's still
                // on top (the draw takes it): the life is gained as the
                // cards are drawn, nothing observable happening in between
                // (rule 608.2c; the triggers both cause wait until it has
                // resolved, 603.3).
                Effect::seq(vec![
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::Quantity {
                            of: top(),
                            what: Quantity::Toughness,
                        },
                    },
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::Quantity {
                            of: top(),
                            what: Quantity::Power,
                        },
                    },
                ]),
            ),
        ]),
    )
}
