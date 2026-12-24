use crate::ids::HARBOR_GUARDIAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Harbor Guardian: Reach (This creature can block creatures with flying.)
// Whenever this creature attacks, defending player may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARBOR_GUARDIAN,
        "Harbor Guardian",
        "{2}{W}{U}",
        &["Gargoyle"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::ChosenBy {
                chooser: PlayerRef::DefendingPlayer,
                effect: Box::new(Effect::Optional {
                    effect: Box::new(Effect::DrawCards {
                        player: PlayerRef::DefendingPlayer,
                        count: Amount::Fixed(1),
                    }),
                }),
            },
        )
        .with_text("Whenever this creature attacks, defending player may draw a card."),
    )
}
