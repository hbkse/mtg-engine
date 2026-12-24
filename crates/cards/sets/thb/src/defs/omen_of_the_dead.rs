use crate::helpers::*;
use crate::ids::OMEN_OF_THE_DEAD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Omen of the Dead: Flash
// When this enchantment enters, return target creature card from your graveyard to your hand.
// {2}{B}, Sacrifice this enchantment: Scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OMEN_OF_THE_DEAD, "Omen of the Dead", "{B}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Creature)
                        .you_own(),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("When this enchantment enters, return target creature card from your graveyard to your hand."),
        )
        .with_ability(omen_scry("{2}{B}"))
}
