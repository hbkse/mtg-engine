use crate::ids::ELMAR_ULVENWALD_INFORMANT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Elmar, Ulvenwald Informant: Haste
// Whenever you cast your second spell each turn, untap target creature, then investigate. (Create a colorless Clue artifact token with "{2}, Sacrifice this artifact: Draw a card.")
// Partner—Friends forever (You can have two commanders if both have this ability.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELMAR_ULVENWALD_INFORMANT, "Elmar, Ulvenwald Informant", "{1}{R}{G}", &["Human"], 3, 2)
        .legendary()
        .with_keywords(&[Keyword::Haste, Keyword::Partner])
        .with_ability(
            Ability::triggered(
                Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
                vec![TargetSpec::creature()],
                Effect::seq(vec![Effect::Untap(Objects::Target(0)), Effect::investigate()]),
            )
            .with_text("Whenever you cast your second spell each turn, untap target creature, then investigate."),
        )
}
