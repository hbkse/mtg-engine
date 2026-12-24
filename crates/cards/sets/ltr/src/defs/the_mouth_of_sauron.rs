use crate::helpers::*;
use crate::ids::THE_MOUTH_OF_SAURON;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Mouth of Sauron: When The Mouth of Sauron enters, target player mills three cards. Then amass Orcs X, where X is the number of instant and sorcery cards in that player's graveyard. (Put X +1/+1 counters on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_MOUTH_OF_SAURON,
        "The Mouth of Sauron",
        "{3}{U}{B}",
        &["Human", "Advisor"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(3),
                },
                Effect::amass(
                    PlayerRef::Controller,
                    "Orc",
                    count(
                        ObjectFilter::card_in_graveyard()
                            .any_type(&[CardType::Instant, CardType::Sorcery])
                            .controlled_by_target(0),
                    ),
                ),
            ]),
        )
        .with_text("When The Mouth of Sauron enters, target player mills three cards. Then amass Orcs X, where X is the number of instant and sorcery cards in that player's graveyard. (Put X +1/+1 counters on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)"),
    )
}
