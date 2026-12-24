use crate::helpers::*;
use crate::ids::CHARRED_GRAVEROBBER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Charred Graverobber: When this creature enters, return target outlaw card from your graveyard to your hand. (Assassins, Mercenaries, Pirates, Rogues, and Warlocks are outlaws.)
// Escape—{3}{B}{B}, Exile four other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
// This creature escapes with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHARRED_GRAVEROBBER,
        "Charred Graverobber",
        "{2}{B}",
        &["Skeleton", "Mercenary"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            // Rule 700.12: any outlaw card, not only a creature card.
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_own().with(outlaw()),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text(
            "When this creature enters, return target outlaw card from your graveyard to your hand.",
        ),
    )
    .with_ability(Ability::escape("{3}{B}{B}", 4))
    .with_ability(Ability::escapes_with_counters(
        CounterKind::PlusOnePlusOne,
        1,
    ))
}
