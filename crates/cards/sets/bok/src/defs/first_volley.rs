use crate::ids::FIRST_VOLLEY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// First Volley: First Volley deals 1 damage to target creature and 1 damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FIRST_VOLLEY, "First Volley", "{1}{R}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![Effect::damage_at_once(
                Objects::This,
                vec![
                    (DamageTo::Target(0), Amount::Fixed(1)),
                    (
                        DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                        Amount::Fixed(1),
                    ),
                ],
            )]),
        )
}
