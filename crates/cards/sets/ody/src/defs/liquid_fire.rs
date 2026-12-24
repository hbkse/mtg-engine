use crate::ids::LIQUID_FIRE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Liquid Fire: As an additional cost to cast this spell, choose a number between 0 and 5.
// Liquid Fire deals X damage to target creature and 5 minus X damage to that creature's controller, where X is the chosen number.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LIQUID_FIRE, "Liquid Fire", "{4}{R}{R}")
        .with_ability(Ability::AdditionalCost(Cost::ChooseX { min: 0, max: 5 }))
        .spell(
            vec![TargetSpec::creature()],
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (DamageTo::Target(0), Amount::X),
                    (
                        DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                        Amount::Minus(Box::new(Amount::Fixed(5)), Box::new(Amount::X)),
                    ),
                ],
            ),
        )
}
