use crate::helpers::*;
use crate::ids::MOURNERS_SURPRISE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Mourner's Surprise: Return up to one target creature card from your graveyard to your hand. Create a 1/1 red Mercenary creature token with "{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MOURNERS_SURPRISE, "Mourner's Surprise", "{1}{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard()).optional()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            create_mercenary(Amount::Fixed(1)),
        ]),
    )
}
