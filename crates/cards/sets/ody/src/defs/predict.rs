use crate::helpers::*;
use crate::ids::PREDICT;
use mtg_engine_core::ability::EnterChoiceKind;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Predict: Choose a card name, then target player mills a card. If a card with the chosen name was milled this way, you draw two cards. Otherwise, you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PREDICT, "Predict", "{1}{U}")
        // Rules 701.17c-d: the milled card counts wherever it went.
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::ChooseCardName(EnterChoiceKind::CardName),
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(1),
                }
                .named("milled"),
                Effect::if_else(
                    Condition::AmountAtLeast {
                        amount: count(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .among(Objects::named("milled"))
                                .chosen_name(),
                        ),
                        n: 1,
                    },
                    Effect::draw(2),
                    Effect::draw(1),
                ),
            ]),
        )
}
