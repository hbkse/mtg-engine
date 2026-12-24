use crate::ids::MIND_GRIND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Mind Grind: Each opponent reveals cards from the top of their library until they reveal X land cards, then puts all cards revealed this way into their graveyard. X can't be 0.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MIND_GRIND, "Mind Grind", "{X}{U}{B}")
        // Rules 107.3 / 601.2b: "X can't be 0", judged with X announced.
        .with_ability(Ability::CastOnly(Condition::AmountAtLeast {
            amount: Amount::X,
            n: 1,
        }))
        .spell(
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                // Rule 701.20a: revealed until X land cards are; all of
                // them go to the graveyard.
                effect: Box::new(Effect::RevealUntil {
                    player: PlayerRef::ThatPlayer,
                    filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                    destination: CardDestination::Graveyard,
                    rest: RestDestination::Graveyard,
                    count: Some(Amount::X),
                    choose: None,
                }),
            },
        )
}
