use crate::helpers::*;
use crate::ids::MASTER_PAKKU;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Master Pakku: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// Whenever Master Pakku becomes tapped, target player mills X cards, where X is the number of Lesson cards in your graveyard. (They put the top X cards of their library into their graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MASTER_PAKKU,
        "Master Pakku",
        "{1}{U}",
        &["Human", "Advisor", "Ally"],
        1,
        3,
    )
    .legendary()
    .with_ability(Ability::prowess())
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: count(lessons_in_graveyard()),
            },
        )
        .with_text("Whenever Master Pakku becomes tapped, target player mills X cards, where X is the number of Lesson cards in your graveyard."),
    )
}
