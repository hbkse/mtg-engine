use crate::ids::RAKDOS_THE_SHOWSTOPPER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rakdos, the Showstopper: Flying, trample
// When Rakdos enters, flip a coin for each creature that isn't a Demon, Devil, or Imp. Destroy each creature whose coin comes up tails.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAKDOS_THE_SHOWSTOPPER,
        "Rakdos, the Showstopper",
        "{4}{B}{R}",
        &["Demon"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(
        // Rule 705.2: one coin per creature; the tails ones are tracked
        // and destroyed together.
        Ability::when_enters(Effect::seq(vec![
            Effect::flip_coin_for_each(Objects::Matching(
                ObjectFilter::creature()
                    .not_subtype("Demon")
                    .not_subtype("Devil")
                    .not_subtype("Imp"),
            )).named("wins"),
            Effect::Destroy(Objects::named("wins")),
        ]))
        .with_text("When Rakdos enters, flip a coin for each creature that isn't a Demon, Devil, or Imp. Destroy each creature whose coin comes up tails."),
    )
}
