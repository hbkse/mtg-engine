use crate::ids::TRAPPED_IN_THE_SCREEN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Trapped in the Screen: Ward {2} (Whenever this enchantment becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// When this enchantment enters, exile target artifact, creature, or enchantment an opponent controls until this enchantment leaves the battlefield.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::enchantment(TRAPPED_IN_THE_SCREEN, "Trapped in the Screen", "{2}{W}")
        .with_ability(Ability::ward("{2}", 0))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent().opponent_controls().any_of(vec![
                        any().with_type(CardType::Artifact),
                        any().with_type(CardType::Creature),
                        any().with_type(CardType::Enchantment),
                    ]),
                )],
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                },
            )
            .with_text("When this enchantment enters, exile target artifact, creature, or enchantment an opponent controls until this enchantment leaves the battlefield."),
        )
}
