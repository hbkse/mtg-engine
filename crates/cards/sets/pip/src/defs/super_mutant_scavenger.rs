use crate::ids::SUPER_MUTANT_SCAVENGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Super Mutant Scavenger: Trample
// When this creature enters or dies, return up to one target Aura or Equipment card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SUPER_MUTANT_SCAVENGER, "Super Mutant Scavenger", "{4}{G}", &["Mutant", "Warrior"], 5, 5)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_dies()]),
                vec![
                    TargetSpec::object(
                        ObjectFilter::card_in_graveyard()
                            .you_own()
                            .subtype("Aura")
                            .subtype("Equipment"),
                    )
                    .optional(),
                ],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("When this creature enters or dies, return up to one target Aura or Equipment card from your graveyard to your hand."),
        )
}
