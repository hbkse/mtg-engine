use crate::ids::GOBLIN_GUIDE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Goblin Guide: Haste
// Whenever this creature attacks, defending player reveals the top card of their library. If it's a land card, that player puts it into their hand.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::DefendingPlayer,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        GOBLIN_GUIDE,
        "Goblin Guide",
        "{R}",
        &["Goblin", "Scout"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::Reveal(top()),
                Effect::when(
                    Condition::Matches {
                        what: top(),
                        filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                    },
                    Effect::ReturnToHand(top()),
                ),
            ]),
        )
        .with_text("Whenever this creature attacks, defending player reveals the top card of their library. If it's a land card, that player puts it into their hand."),
    )
}
