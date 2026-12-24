use crate::ids::SYPHON_LIFE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Syphon Life: Target player loses 2 life and you gain 2 life.
// Retrace (You may cast this card from your graveyard by discarding a land card in addition to paying its other costs.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SYPHON_LIFE, "Syphon Life", "{1}{B}{B}")
        .with_ability(Ability::retrace())
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(2),
                },
                Effect::gain_life(2),
            ]),
        )
}
