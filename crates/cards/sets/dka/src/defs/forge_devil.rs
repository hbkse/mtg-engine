use crate::ids::FORGE_DEVIL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Forge Devil: When this creature enters, it deals 1 damage to target creature and 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FORGE_DEVIL, "Forge Devil", "{R}", &["Devil"], 1, 1).with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::seq(vec![Effect::damage_at_once(
                Objects::This,
                vec![
                    (DamageTo::Target(0), Amount::Fixed(1)),
                    (DamageTo::Players(PlayerRef::Controller), Amount::Fixed(1)),
                ],
            )]),
        )
        .with_text(
            "When this creature enters, it deals 1 damage to target creature and 1 damage to you.",
        ),
    )
}
