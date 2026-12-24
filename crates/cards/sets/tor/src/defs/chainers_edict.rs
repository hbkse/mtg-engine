use crate::ids::CHAINERS_EDICT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chainer's Edict: Target player sacrifices a creature of their choice.
// Flashback {5}{B}{B} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CHAINERS_EDICT, "Chainer's Edict", "{1}{B}")
        .spell(
            vec![TargetSpec::player()],
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        )
        .with_ability(Ability::flashback("{5}{B}{B}"))
}
