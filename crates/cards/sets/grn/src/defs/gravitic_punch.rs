use crate::ids::GRAVITIC_PUNCH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Gravitic Punch: Target creature you control deals damage equal to its power to target player.
// Jump-start (You may cast this card from your graveyard by discarding a card in addition to paying its other costs. Then exile this card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GRAVITIC_PUNCH, "Gravitic Punch", "{3}{R}")
        .with_ability(Ability::jump_start())
        .spell(
            vec![TargetSpec::creature().you_control(), TargetSpec::player()],
            Effect::DealDamage {
                from: Objects::Target(0),
                to: DamageTo::Target(1),
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
            },
        )
}
