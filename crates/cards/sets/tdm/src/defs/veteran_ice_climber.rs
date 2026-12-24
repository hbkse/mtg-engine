use crate::ids::VETERAN_ICE_CLIMBER;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Veteran Ice Climber: Vigilance
// This creature can't be blocked.
// Whenever this creature attacks, up to one target player mills cards equal to this creature's power. (They put that many cards from the top of their library into their graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VETERAN_ICE_CLIMBER,
        "Veteran Ice Climber",
        "{1}{U}",
        &["Human", "Scout"],
        1,
        3,
    )
    .with_keywords(&[Vigilance])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::player().optional()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("Whenever this creature attacks, up to one target player mills cards equal to this creature's power."),
    )
}
