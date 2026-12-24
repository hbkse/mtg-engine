use crate::helpers::*;
use crate::ids::CHTHONIAN_NIGHTMARE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chthonian Nightmare: When this enchantment enters, you get {E}{E}{E} (three energy counters).
// Pay X {E}, Sacrifice a creature, Return this enchantment to its owner's hand: Return target creature card with mana value X from your graveyard to the battlefield. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CHTHONIAN_NIGHTMARE, "Chthonian Nightmare", "{1}{B}")
        .with_ability(
            Ability::when_enters(Effect::energy(PlayerRef::Controller, 3)).with_text(
                "When this enchantment enters, you get {E}{E}{E} (three energy counters).",
            ),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![
                    Cost::PayEnergyAmount(Amount::X),
                    Cost::SacrificeMatching(ObjectFilter::creature()),
                    Cost::ReturnThisToHand,
                ],
                vec![TargetSpec::object(
                    creature_card_in_your_graveyard().mana_value_amount(Amount::X),
                )],
                Effect::put_onto_battlefield(Objects::Target(0)),
            )
            .with_text("Pay X {E}, Sacrifice a creature, Return this enchantment to its owner's hand: Return target creature card with mana value X from your graveyard to the battlefield. Activate only as a sorcery."),
        )
}
