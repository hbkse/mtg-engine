use crate::helpers::*;
use crate::ids::FOLIO_OF_FANCIES;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Folio of Fancies: Players have no maximum hand size.
// {X}{X}, {T}: Each player draws X cards.
// {2}{U}, {T}: Each opponent mills cards equal to the number of cards in their hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FOLIO_OF_FANCIES, "Folio of Fancies", "{1}{U}")
        .with_subtypes(&["Book"])
        .with_ability(Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::Any,
            ability: Box::new(StaticAbility::NoMaximumHandSize),
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{X}{X}"), Cost::Tap],
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::EachPlayer,
                    count: Amount::X,
                },
            )
            .with_text("{X}{X}, {T}: Each player draws X cards."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}{U}"), Cost::Tap],
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::Mill {
                        player: PlayerRef::ThatPlayer,
                        count: count(
                            ObjectFilter::card_in_hand().owned_by(ControllerFilter::ThatPlayer),
                        ),
                    }),
                },
            )
            .with_text("{2}{U}, {T}: Each opponent mills cards equal to the number of cards in their hand."),
        )
}
