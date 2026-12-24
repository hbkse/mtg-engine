use crate::ids::SONIC_ASSAULT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Sonic Assault: Tap target creature. Sonic Assault deals 2 damage to that creature's controller.
// Jump-start (You may cast this card from your graveyard by discarding a card in addition to paying its other costs. Then exile this card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SONIC_ASSAULT, "Sonic Assault", "{1}{U}{R}")
        .with_ability(Ability::jump_start())
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                    amount: Amount::Fixed(2),
                },
            ]),
        )
}
