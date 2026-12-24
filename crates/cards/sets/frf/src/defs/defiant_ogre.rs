use crate::helpers::*;
use crate::ids::DEFIANT_OGRE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Defiant Ogre: When this creature enters, choose one —
// • Put a +1/+1 counter on this creature.
// • Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEFIANT_OGRE, "Defiant Ogre", "{5}{R}", &["Ogre", "Warrior"], 3, 5)
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (vec![], plus_one_counter(Objects::This)),
                (
                    vec![TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact))],
                    Effect::Destroy(Objects::Target(0)),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Put a +1/+1 counter on this creature.\n• Destroy target artifact."),
    )
}
