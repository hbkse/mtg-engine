use crate::helpers::*;
use crate::ids::SPARKSMITH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sparksmith: {T}: This creature deals X damage to target creature and X damage to you, where X is the number of Goblins on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPARKSMITH, "Sparksmith", "{1}{R}", &["Goblin"], 1, 1).with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (DamageTo::Target(0), number_of("Goblin")),
                    (
                        DamageTo::Players(PlayerRef::Controller),
                        number_of("Goblin"),
                    ),
                ],
            ),
        )
        .with_text("{T}: This creature deals X damage to target creature and X damage to you, where X is the number of Goblins on the battlefield."),
    )
}
