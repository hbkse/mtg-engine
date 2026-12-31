use crate::ids::SUMMON_LEVIATHAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Summon: Leviathan: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Return each creature that isn't a Kraken, Leviathan, Merfolk, Octopus, or Serpent to its owner's hand.
// II, III — Until end of turn, whenever a Kraken, Leviathan, Merfolk, Octopus, or Serpent attacks, draw a card.
// Ward {2}
pub fn card() -> CardDefinition {
    let sea = || {
        ObjectFilter::permanent()
            .subtype("Kraken")
            .subtype("Leviathan")
            .subtype("Merfolk")
            .subtype("Octopus")
            .subtype("Serpent")
    };
    CardDefinition::saga(SUMMON_LEVIATHAN, "Summon: Leviathan", "{4}{U}{U}")
        .also_type(CardType::Creature)
        .with_subtypes(&["Saga", "Leviathan"])
        .with_pt(6, 6)
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::ReturnToHand(Objects::Matching(
                    ObjectFilter::creature()
                        .not_subtype("Kraken")
                        .not_subtype("Leviathan")
                        .not_subtype("Merfolk")
                        .not_subtype("Octopus")
                        .not_subtype("Serpent"),
                )),
            )
            .with_text("I — Return each creature that isn't a Kraken, Leviathan, Merfolk, Octopus, or Serpent to its owner's hand."),
        )
        .with_ability(
            Ability::chapter(
                &[2, 3],
                vec![],
                // Rule 603.7b: a delayed trigger with a stated duration.
                Effect::delayed(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::attacks(sea()))),
                    Effect::draw(1),
                ),
            )
            .with_text("II, III — Until end of turn, whenever a Kraken, Leviathan, Merfolk, Octopus, or Serpent attacks, draw a card."),
        )
        .with_ability(Ability::ward("{2}", 0))
}
