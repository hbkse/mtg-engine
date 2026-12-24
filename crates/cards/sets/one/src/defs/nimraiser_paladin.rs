use crate::helpers::*;
use crate::ids::NIMRAISER_PALADIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Nimraiser Paladin: Toxic 2 (Players dealt combat damage by this creature also get two poison counters.)
// When this creature enters, return target creature card with mana value 3 or less from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIMRAISER_PALADIN,
        "Nimraiser Paladin",
        "{4}{B}",
        &["Phyrexian", "Knight"],
        4,
        4,
    )
    .with_ability(Ability::toxic(2))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                creature_card_in_your_graveyard().max_mana_value(3),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return target creature card with mana value 3 or less from your graveyard to your hand."),
    )
}
